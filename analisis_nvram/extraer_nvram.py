#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Extrae el almacén NVAR de AMI de una imagen BIOS HP y cruza las variables
con las definiciones HII/IFR del módulo Setup para producir un inventario
legible de variables y ajustes NVRAM.

Requiere haber extraído la imagen con UEFIExtract NE y los IFR con
IFRExtractor-RS. Los resultados se escriben en el directorio de salida.
"""
import os, re, csv, json, hashlib, struct, shutil
from pathlib import Path

IMG = Path('/home/tsu/Documents/HP/08819.bin')
IMG_DATA = IMG.read_bytes()
DUMP = Path('/home/tsu/Documents/HP/08819.bin.dump')
OUT = Path('/home/tsu/Documents/HP/analisis_nvram')
OUT.mkdir(exist_ok=True)

GUID_RE = r'[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}'

# ----------------------------------------------------------------------------
# 1. Inventario NVAR a partir del árbol extraído por UEFIExtract
# ----------------------------------------------------------------------------
def find_nvar_store_dir():
    hits = [p for p in DUMP.rglob('0 NVAR store') if p.is_dir()]
    # el store principal está en "2 BIOS region/1 FA4974FC..."; el otro es la
    # copia de defaults dentro de un FV anidado.
    for p in hits:
        if '1 FA4974FC-AF1D-4E5D-BDC5-DACD6D27BAEC' in str(p):
            return p
    return hits[0]

STORE = find_nvar_store_dir()
STD = STORE / '0 StdDefaults'

def read_info(d):
    p = d / 'info.txt'
    info = {}
    if p.exists():
        for line in p.read_text(encoding='utf-8', errors='replace').splitlines():
            if ': ' in line:
                k, v = line.split(': ', 1)
                info.setdefault(k.strip(), v.strip())
    return info

def parse_hex(s):
    m = re.match(r'([0-9A-Fa-f]+)h', s)
    if m:
        return int(m.group(1), 16)
    m = re.match(r'(0x[0-9A-Fa-f]+)', s)
    if m:
        return int(m.group(1), 16)
    m = re.match(r'(\d+)', s)
    return int(m.group(1)) if m else None

def load_nvar_vars():
    variables = []
    container = None
    # contenedor StdDefaults
    ci = read_info(STD)
    if ci:
        if (STD / 'body.bin').exists():
            cb = (STD / 'body.bin').read_bytes()
        else:
            base = parse_hex(ci.get('Base', ''))
            full = parse_hex(ci.get('Full size', ''))
            hdr = parse_hex(ci.get('Header size', ''))
            cb = IMG_DATA[base + hdr: base + full] if None not in (base, full, hdr) else b''
        container = {
            'name': ci.get('Text', 'StdDefaults'),
            'type': 'contenedor',
            'guid': ci.get('Variable GUID', ''),
            'guid_index': parse_hex(ci.get('GUID index', '0')) if ci.get('GUID index') else None,
            'attributes_hex': ci.get('Attributes', '').split('h')[0] + 'h' if 'h' in ci.get('Attributes', '') else '',
            'attributes_desc': ci.get('Attributes', ''),
            'offset': parse_hex(ci.get('Base', '')),
            'full_size': parse_hex(ci.get('Full size', '')),
            'header_size': parse_hex(ci.get('Header size', '')),
            'body_size': len(cb),
            'sha256': hashlib.sha256(cb).hexdigest(),
            'body': cb,
        }
    for d in sorted(STD.iterdir(), key=lambda p: int(p.name.split()[0]) if p.name.split()[0].isdigit() else 999):
        if not d.is_dir():
            continue
        info = read_info(d)
        guid = info.get('Variable GUID')
        if not guid:
            continue
        body = (d / 'body.bin').read_bytes() if (d / 'body.bin').exists() else b''
        attrs = info.get('Attributes', '')
        attr_hex = ''
        m = re.match(r'([0-9A-Fa-f]+)h', attrs)
        if m:
            attr_hex = '0x' + m.group(1)
        variables.append({
            'name': info.get('Text', d.name),
            'type': 'variable',
            'guid': guid,
            'guid_index': parse_hex(info.get('GUID index', '0')) if info.get('GUID index') else None,
            'attributes_hex': attr_hex,
            'attributes_desc': attrs,
            'offset': parse_hex(info.get('Base', '')),
            'full_size': parse_hex(info.get('Full size', '')),
            'header_size': parse_hex(info.get('Header size', '')),
            'body_size': len(body),
            'sha256': hashlib.sha256(body).hexdigest(),
            'body': body,
        })
    return container, variables

CONTAINER, NVAR_VARS = load_nvar_vars()
NVAR_BY_KEY = {(v['guid'].lower(), v['name']): v for v in NVAR_VARS}
NVAR_BY_NAME = {}
for v in NVAR_VARS:
    NVAR_BY_NAME.setdefault(v['name'], []).append(v)

# GUID stores
GUID_STORES = {}
_nested_dir = next((p for p in STD.iterdir() if p.is_dir() and 'GUID store' in p.name), None)
_outer_dir = next((p for p in STORE.iterdir() if p.is_dir() and 'GUID store' in p.name), None)
nested_gs = _nested_dir / 'body.bin' if _nested_dir else None
outer_gs = _outer_dir / 'body.bin' if _outer_dir else None
def guids_from_store(b):
    out = []
    for i in range(0, len(b) - 15, 16):
        d1, d2, d3 = struct.unpack('<IHH', b[i:i+8])
        out.append(f'{d1:08X}-{d2:04X}-{d3:04X}-{b[i+8:i+10].hex().upper()}-{b[i+10:i+16].hex().upper()}')
    return out
if nested_gs and nested_gs.exists():
    # en el store NVAR el índice 0 corresponde al último GUID del array
    GUID_STORES['nested'] = list(reversed(guids_from_store(nested_gs.read_bytes())))
if outer_gs and outer_gs.exists():
    GUID_STORES['outer'] = list(reversed(guids_from_store(outer_gs.read_bytes())))

# ----------------------------------------------------------------------------
# 2. Parser IFR
# ----------------------------------------------------------------------------
def collapse_quoted(text):
    # Une líneas lógicas de preguntas multilínea (Help repartido en varias
    # líneas). La implementación anterior alternaba estado con cada '"', por
    # lo que comillas sueltas dentro de un Help (p. ej. Setup.txt:2770
    # '... 0x9.""', 3056 'This "BIOS only" feature' o 3517) desbalanceaban el
    # estado y colapsaban cientos de líneas en una sola mega-línea, perdiendo
    # enteros formularios (p. ej. 0x2744 "Config TDP Configurations").
    # Regla nueva: solo se continúa acumulando si la línea es el inicio de
    # una pregunta (OneOf/CheckBox/...) y todavía no contiene QuestionFlags
    # (o Flags: para Subtitle/Text, que no parseamos como preguntas); en
    # cuanto aparece QuestionFlags la línea lógica termina. Las comillas
    # dentro del Help ya no afectan al agrupado.
    lines = text.split('\n')
    out = []
    buffer = None
    for line in lines:
        if buffer is not None:
            buffer = buffer.rstrip() + ' ' + line.strip()
            if 'QuestionFlags:' in buffer or 'Flags:' in buffer:
                out.append(buffer)
                buffer = None
            continue
        if (re.match(r'^\s*(OneOf|CheckBox|Numeric|String|Password|OrderedList) Prompt:', line)
                and 'QuestionFlags:' not in line and 'Flags:' not in line):
            buffer = line
            continue
        out.append(line)
    if buffer is not None:
        out.append(buffer)
    return '\n'.join(out)

def line_indent(s):
    return len(s) - len(s.lstrip(' \t'))

def parse_ifr(path):
    raw = Path(path).read_text(encoding='utf-8', errors='replace')
    text = collapse_quoted(raw)
    d = {'file': str(path), 'formset_guid': '', 'formset_title': '',
         'varstores': {}, 'forms': {}, 'questions': []}
    form_stack = []   # (indent, form_id, title)
    current_form = None
    current_form_id = None
    last_q = None
    for line in text.split('\n'):
        if not line.strip():
            continue
        ind = line_indent(line)
        m = re.match(r'^FormSet Guid: (' + GUID_RE + r'), Title: "(.*?)"', line)
        if m:
            d['formset_guid'] = m.group(1)
            d['formset_title'] = m.group(2)
            continue
        m = re.match(r'^\s*VarStore(?:Efi)? Guid: (' + GUID_RE + r'), VarStoreId: (0x[0-9A-Fa-f]+), (?:Attributes: (0x[0-9A-Fa-f]+), )?Size: (0x[0-9A-Fa-f]+), Name: "(.*?)"', line)
        if m:
            vs = {'guid': m.group(1), 'id': int(m.group(2), 16),
                  'attributes': m.group(3), 'size': int(m.group(4), 16),
                  'name': m.group(5)}
            d['varstores'][vs['id']] = vs
            continue
        m = re.match(r'^\s*Form FormId: (0x[0-9A-Fa-f]+), Title: "(.*?)"', line)
        if m:
            while form_stack and form_stack[-1][0] >= ind:
                form_stack.pop()
            form_stack.append((ind, int(m.group(1), 16), m.group(2)))
            current_form_id, current_form = form_stack[-1][1], form_stack[-1][2]
            d['forms'][current_form_id] = current_form
            last_q = None
            continue
        # cierre de un Form (End con indentación <= la del Form)
        if re.match(r'^\s*End\s*$', line) and form_stack and ind <= form_stack[-1][0]:
            form_stack.pop()
            if form_stack:
                current_form_id, current_form = form_stack[-1][1], form_stack[-1][2]
            else:
                current_form_id, current_form = None, None
            last_q = None
            continue
        # Help puede contener comillas sueltas (p. ej. '"BIOS only"'), así
        # que Prompt/Help van en greedy hasta el último '", Help: "' /
        # '", QuestionFlags:' de la línea lógica.
        m = re.match(r'^\s*(OneOf|CheckBox|Numeric|String|Password|OrderedList) Prompt: "(.*)", Help: "(.*)", QuestionFlags: (0x[0-9A-Fa-f]+), QuestionId: (0x[0-9A-Fa-f]+), (.*)$', line)
        if m:
            qtype, prompt, help_, qflags, qid, rest = m.groups()
            q = {'type': qtype, 'prompt': prompt.replace('\\n', ' ').strip(),
                 'help': help_.replace('\\n', ' ').strip(),
                 'question_flags': int(qflags, 16), 'question_id': int(qid, 16),
                 'varstore_id': None, 'offset': None, 'size_bits': None,
                 'min': None, 'max': None, 'step': None,
                 'min_size': None, 'max_size': None, 'flags': None,
                 'default': None, 'mfg_default': None, 'options': [],
                 'form': current_form, 'form_id': current_form_id}
            mv = re.search(r'VarStoreId: (0x[0-9A-Fa-f]+)', rest)
            if mv:
                q['varstore_id'] = int(mv.group(1), 16)
            mo = re.search(r'VarOffset: (0x[0-9A-Fa-f]+)', rest)
            if not mo:
                mo = re.search(r'VarStoreInfo: (0x[0-9A-Fa-f]+)', rest)
            if mo:
                q['offset'] = int(mo.group(1), 16)
            ms = re.search(r'(?<!Min)(?<!Max)Size: (0x[0-9A-Fa-f]+|\d+)', rest)
            if ms:
                q['size_bits'] = int(ms.group(1), 0)
            mm = re.search(r'MinSize: (0x[0-9A-Fa-f]+|\d+)', rest)
            if mm:
                q['min_size'] = int(mm.group(1), 0)
            mm = re.search(r'MaxSize: (0x[0-9A-Fa-f]+|\d+)', rest)
            if mm:
                q['max_size'] = int(mm.group(1), 0)
            mm = re.search(r'(?<!Size )Min: (0x[0-9A-Fa-f]+|\d+)', rest)
            if mm:
                q['min'] = int(mm.group(1), 0)
            mm = re.search(r'Max: (0x[0-9A-Fa-f]+|\d+)', rest)
            if mm:
                q['max'] = int(mm.group(1), 0)
            mm = re.search(r'Step: (0x[0-9A-Fa-f]+|\d+)', rest)
            if mm:
                q['step'] = int(mm.group(1), 0)
            mm = re.search(r'Flags: (0x[0-9A-Fa-f]+)', rest)
            if mm:
                q['flags'] = int(mm.group(1), 16)
            mm = re.search(r'(?:^|, )Default: (\w+)', rest)
            if mm:
                q['default'] = mm.group(1)
            mm = re.search(r'MfgDefault: (\w+)', rest)
            if mm:
                q['mfg_default'] = mm.group(1)
            d['questions'].append(q)
            last_q = q
            continue
        m = re.match(r'^\s*OneOfOption Option: "(.*?)" Value: (\d+|0x[0-9A-Fa-f]+)(.*)$', line)
        if m and last_q is not None and last_q['type'] == 'OneOf':
            last_q['options'].append({'text': m.group(1), 'value': int(m.group(2), 0),
                                      'default': 'Default' in m.group(3),
                                      'mfg_default': 'MfgDefault' in m.group(3)})
            continue
        m = re.match(r'^\s*Default DefaultId: (0x[0-9A-Fa-f]+) Value: (.*)$', line)
        if m and last_q is not None and last_q['type'] == 'Numeric':
            if int(m.group(1), 16) == 0 and last_q['default'] is None:
                last_q['default'] = m.group(2).strip()
            continue
    for q in d['questions']:
        vs = d['varstores'].get(q['varstore_id']) if q['varstore_id'] is not None else None
        q['varstore_name'] = vs['name'] if vs else None
        q['varstore_guid'] = vs['guid'] if vs else None
        q['varstore_size'] = vs['size'] if vs else None
    return d

IFR_FILES = sorted(DUMP.rglob('*.ifr.txt'))
IFRS = [parse_ifr(p) for p in IFR_FILES]
# selección explícita del formset principal
MAIN_IFR = next(x for x in IFRS if x['formset_guid'].upper() == '7B59104A-C00D-4158-87FF-F04D6396A915')

# ----------------------------------------------------------------------------
# 3. Decodificación de valores
# ----------------------------------------------------------------------------
def width_for(q):
    if q['type'] == 'CheckBox':
        return 1
    if q['type'] in ('OneOf', 'Numeric'):
        bits = q['size_bits'] or 8
        return max(1, bits // 8)
    if q['type'] in ('String', 'Password'):
        # IFR MinSize/MaxSize están en caracteres; los String de HII son UCS-2/UTF-16LE
        return (q['max_size'] or 0) * 2
    if q['type'] == 'OrderedList':
        return max(1, (q['size_bits'] or 8) // 8)
    return 1

def decode_string(b):
    if not b:
        return ''
    # UTF-16LE si hay muchos ceros en posiciones altas
    if len(b) >= 2 and sum(1 for i in range(1, len(b), 2) if b[i] == 0) >= max(1, len(b)//4):
        try:
            s = b.decode('utf-16le', errors='replace')
        except Exception:
            s = b.decode('latin-1', errors='replace')
    else:
        s = b.decode('utf-8', errors='replace')
    return s.split('\x00')[0]

def decode_value(q, body):
    if q['offset'] is None or body is None:
        return None, None, None
    w = width_for(q)
    if w == 0:
        return None, None, 'sin tamaño'
    off = q['offset']
    raw = body[off:off+w]
    if len(raw) < w:
        # leer lo disponible; marcar truncado
        pass
    if not raw:
        return None, '', 'offset fuera del body'
    if q['type'] == 'OneOf':
        val = int.from_bytes(raw, 'little')
        for opt in q['options']:
            if opt['value'] == val:
                return f"{opt['text']} ({val})", raw.hex(), f'{val}'
        return f"0x{val:X} ({val})", raw.hex(), f'{val}'
    if q['type'] == 'CheckBox':
        val = int.from_bytes(raw, 'little')
        txt = {0: 'Disabled', 1: 'Enabled'}.get(val, f'0x{val:X}')
        return f'{txt} ({val})', raw.hex(), f'{val}'
    if q['type'] == 'Numeric':
        val = int.from_bytes(raw, 'little')
        return f'{val} (0x{val:X})', raw.hex(), f'{val}'
    if q['type'] == 'String':
        s = decode_string(raw)
        return s, raw.hex(), s
    if q['type'] == 'Password':
        return ('<establecida>' if any(raw) else '<vacía>'), raw.hex(), None
    if q['type'] == 'OrderedList':
        val = int.from_bytes(raw, 'little')
        return f'0x{val:X} ({val})', raw.hex(), f'{val}'
    return None, raw.hex(), None

def default_text(q):
    if q['type'] == 'OneOf':
        for o in q['options']:
            if o.get('default'):
                return f"{o['text']} ({o['value']})"
        return None
    if q['type'] == 'CheckBox':
        if q['default'] in ('Enabled', 'Disabled'):
            return f"{q['default']} ({1 if q['default']=='Enabled' else 0})"
        return q['default']
    if q['type'] == 'Numeric':
        return q['default']
    return q['default']

def mfg_default_text(q):
    if q['type'] == 'OneOf':
        for o in q['options']:
            if o.get('mfg_default'):
                return f"{o['text']} ({o['value']})"
        return None
    if q['type'] == 'CheckBox':
        return q['mfg_default']
    return None

def options_text(q):
    if q['type'] == 'OneOf':
        return '; '.join(f"{o['text']}={o['value']}" + ('*' if o.get('default') else '') for o in q['options'])
    if q['type'] == 'CheckBox':
        return 'Disabled=0; Enabled=1'
    if q['type'] == 'Numeric':
        return f"Min={q['min']}; Max={q['max']}; Step={q['step']}"
    if q['type'] in ('String', 'Password'):
        return f"MinSize={q['min_size']}; MaxSize={q['max_size']}"
    return ''

# ----------------------------------------------------------------------------
# 4. Tablas de salida
# ----------------------------------------------------------------------------
def nvar_lookup(q):
    if not q['varstore_guid'] or not q['varstore_name']:
        return None
    return NVAR_BY_KEY.get((q['varstore_guid'].lower(), q['varstore_name']))

# variables
with open(OUT / 'nvram_variables.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.writer(fh)
    w.writerow(['Nombre', 'Tipo', 'GUID', 'IndiceGUID', 'Atributos', 'DescripcionAtributos',
                'OffsetImagen', 'TamanoTotal', 'TamanoCabecera', 'TamanoDatos', 'SHA256', 'DatosHex'])
    rows = ([CONTAINER] if CONTAINER else []) + NVAR_VARS
    for v in rows:
        w.writerow([v['name'], v['type'], v['guid'], v['guid_index'], v['attributes_hex'],
                    v['attributes_desc'], f"0x{v['offset']:X}" if v['offset'] is not None else '',
                    v['full_size'], v['header_size'], v['body_size'], v['sha256'], v['body'].hex()])

# JSON variables
with open(OUT / 'nvram_variables.json', 'w', encoding='utf-8') as fh:
    json.dump({
        'imagen': str(IMG),
        'store': str(STORE),
        'contenedor': {k: v for k, v in CONTAINER.items() if k != 'body'} if CONTAINER else None,
        'guids_store_anidado': GUID_STORES.get('nested', []),
        'guids_store_externo': GUID_STORES.get('outer', []),
        'variables': [{k: v for k, v in x.items() if k != 'body'} for x in NVAR_VARS],
    }, fh, indent=2, ensure_ascii=False)

# raw bodies
RAW = OUT / 'nvram_raw'
RAW.mkdir(exist_ok=True)
for v in NVAR_VARS:
    (RAW / f"{v['name']}.bin").write_bytes(v['body'])

# varstores de todos los formsets
vs_rows = []
seen = set()
for d in IFRS:
    for vid, vs in sorted(d['varstores'].items()):
        key = (vs['guid'].upper(), vs['name'], vs['size'])
        nv = NVAR_BY_KEY.get((vs['guid'].lower(), vs['name']))
        vs_rows.append({
            'formset_guid': d['formset_guid'], 'formset_title': d['formset_title'],
            'varstore_id': f'0x{vid:X}', 'varstore_name': vs['name'],
            'varstore_guid': vs['guid'], 'size': vs['size'], 'attributes': vs['attributes'],
            'presente_en_store': 'SI' if nv else 'NO',
            'tamano_body_nvar': nv['body_size'] if nv else '',
        })
with open(OUT / 'nvram_varstores.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=list(vs_rows[0].keys()))
    w.writeheader(); w.writerows(vs_rows)

# preguntas / ajustes
q_rows = []
for d in IFRS:
    for q in d['questions']:
        if q['varstore_id'] is None or q['offset'] is None:
            continue
        nv = nvar_lookup(q)
        body = nv['body'] if nv else None
        current, rawhex, _ = decode_value(q, body)
        q_rows.append({
            'formset_guid': d['formset_guid'], 'formset_title': d['formset_title'],
            'form_id': f'0x{q["form_id"]:X}' if q['form_id'] is not None else '',
            'form_title': q['form'] or '',
            'question_id': f'0x{q["question_id"]:X}',
            'tipo': q['type'],
            'nombre': q['prompt'],
            'ayuda': q['help'],
            'varstore': q['varstore_name'] or '',
            'varstore_guid': q['varstore_guid'] or '',
            'varstore_size': q['varstore_size'] if q['varstore_size'] is not None else '',
            'offset': f'0x{q["offset"]:X}',
            'ancho_bytes': width_for(q),
            'flags': f'0x{q["flags"]:X}' if q['flags'] is not None else '',
            'min': q['min'], 'max': q['max'], 'step': q['step'],
            'default': default_text(q) or '',
            'mfg_default': mfg_default_text(q) or '',
            'opciones': options_text(q),
            'valor_actual': current if current is not None else '',
            'raw_hex': rawhex or '',
            'en_store_nvar': 'SI' if nv else 'NO',
        })

FIELDS = ['formset_guid', 'formset_title', 'form_id', 'form_title', 'question_id', 'tipo',
          'nombre', 'ayuda', 'varstore', 'varstore_guid', 'varstore_size', 'offset',
          'ancho_bytes', 'flags', 'min', 'max', 'step', 'default', 'mfg_default', 'opciones',
          'valor_actual', 'raw_hex', 'en_store_nvar']
with open(OUT / 'nvram_settings.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=FIELDS)
    w.writeheader(); w.writerows(q_rows)

# solo los ajustes de variables presentes en el store NVAR
nvar_rows = [r for r in q_rows if r['en_store_nvar'] == 'SI']
with open(OUT / 'nvram_settings_solo_store.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=FIELDS)
    w.writeheader(); w.writerows(nvar_rows)

# offsets únicos por variable (deduplicado)
uniq = {}
for r in nvar_rows:
    key = (r['varstore_guid'], r['varstore'], r['offset'], r['ancho_bytes'])
    u = uniq.setdefault(key, {
        'varstore': r['varstore'], 'varstore_guid': r['varstore_guid'],
        'offset': r['offset'], 'ancho_bytes': r['ancho_bytes'],
        'nombres': [], 'tipos': set(), 'opciones': set(), 'valor_actual': r['valor_actual'],
        'raw_hex': r['raw_hex'], 'formularios': set(), 'default': set(),
    })
    if r['nombre'] and r['nombre'] not in u['nombres']:
        u['nombres'].append(r['nombre'])
    u['tipos'].add(r['tipo'])
    if r['opciones']:
        u['opciones'].add(r['opciones'])
    if r['form_title']:
        u['formularios'].add(r['form_title'])
    if r['default']:
        u['default'].add(r['default'])
rows = []
for u in sorted(uniq.values(), key=lambda x: (x['varstore'], int(x['offset'], 16))):
    rows.append({
        'varstore': u['varstore'], 'varstore_guid': u['varstore_guid'],
        'offset': u['offset'], 'ancho_bytes': u['ancho_bytes'],
        'nombres': ' | '.join(u['nombres']),
        'tipos': ','.join(sorted(u['tipos'])),
        'valor_actual': u['valor_actual'], 'raw_hex': u['raw_hex'],
        'default': ' | '.join(sorted(u['default'])),
        'opciones': ' || '.join(sorted(u['opciones'])),
        'formularios': ' | '.join(sorted(u['formularios'])),
    })
with open(OUT / 'nvram_offsets_solo_store.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
    w.writeheader(); w.writerows(rows)

# resumen por variable
summary = []
for v in NVAR_VARS:
    qs = [r for r in nvar_rows if r['varstore_guid'].lower() == v['guid'].lower() and r['varstore'] == v['name']]
    uniq_offsets = {(r['offset'], r['ancho_bytes']) for r in qs}
    summary.append({'variable': v['name'], 'guid': v['guid'], 'tamano': v['body_size'],
                    'preguntas': len(qs), 'offsets_unicos': len(uniq_offsets)})

# ----------------------------------------------------------------------------
# 5. Informe Markdown
# ----------------------------------------------------------------------------
def fmt_size(n):
    return f'0x{n:X} ({n})' if n is not None else ''

md = []
md.append('# Análisis de variables NVRAM — HP BIOS `08819.bin`\n')
md.append('## 1. Identificación de la imagen\n')
md.append('- Imagen: `08819.bin`, 16 MiB, formato **Intel Serial Flash / PCH ROM** (descriptor + región ME + región BIOS).')
md.append('- ID de BIOS: `$BID08819`, versión **F.30**.')
md.append('- Plataforma: **HP OPP 14 TGL DSx / Non-DSx** (Intel Tiger Lake, 11ª generación).')
md.append('- Firmware: **AMI Aptio V**; volúmenes FFSv2 extraídos con UEFITool NE A76; IFR extraído con IFRExtractor-RS 1.6.1.')
md.append('- El archivo `08819.sig` es la firma RSA de la imagen; no contiene variables NVRAM.\n')

md.append('## 2. Almacén NVRAM localizado\n')
md.append(f'- Volumen FV: `0x803000` (el FV principal de NVRAM), archivo `CEF5B9A3-476D-497F-9FDC-E98143E0422C` tipo RAW.')
md.append(f'- Entrada contenedora: **`{CONTAINER["name"]}`**, GUID `{CONTAINER["guid"]}`, atributos `{CONTAINER["attributes_hex"]}`.')
md.append('- Dentro de `StdDefaults` está el store real con las variables y una GUID store de 16 entradas (`0x804E19`).')
md.append('- El store externo tiene otra GUID store de 1 entrada (`0x832FF0`) que resuelve el GUID del contenedor.\n')

md.append('## 3. Variables NVRAM presentes en el binario (21 + contenedor)\n')
md.append('| # | Variable | GUID | Atributos | Offset | Datos |')
md.append('|---:|---|---|---|---:|---:|')
for i, v in enumerate(NVAR_VARS, 1):
    md.append(f"| {i} | `{v['name']}` | `{v['guid']}` | `{v['attributes_hex']}` | `0x{v['offset']:X}` | {fmt_size(v['body_size'])} |")
md.append('')

md.append('## 4. Ajustes HII/IFR que usan esas variables\n')
md.append(f'- Formset principal: `{MAIN_IFR["formset_guid"]}` — **{MAIN_IFR["formset_title"]}**.')
md.append(f'- VarStores declarados en el formset principal: **{len(MAIN_IFR["varstores"])}**.')
md.append(f'- Formularios: **{len(MAIN_IFR["forms"])}**; preguntas con VarStore/offset: **{sum(1 for q in MAIN_IFR["questions"] if q["offset"] is not None)}**.')
md.append(f'- Preguntas que apuntan a variables realmente presentes en el store NVAR: **{len(nvar_rows)}** (offsets únicos: **{len(rows)}**).')
md.append('')
md.append('| Variable | GUID | Tamaño | Preguntas | Offsets únicos |')
md.append('|---|---|---:|---:|---:|')
for s in summary:
    md.append(f"| `{s['variable']}` | `{s['guid']}` | {fmt_size(s['tamano'])} | {s['preguntas']} | {s['offsets_unicos']} |")
md.append('')

md.append('## 5. Archivos generados\n')
md.append('| Archivo | Contenido |')
md.append('|---|---|')
md.append('| `nvram_variables.csv` | Las 21 variables del store + contenedor: GUID, atributos, offset, tamaños, SHA-256 y datos en hexadecimal. |')
md.append('| `nvram_variables.json` | Lo mismo en JSON, con las GUID stores resueltas. |')
md.append('| `nvram_varstores.csv` | Los 86+ VarStores declarados por los formset HII, indicando si están o no en el store del binario. |')
md.append('| `nvram_settings.csv` | Todas las preguntas HII de todos los formsets con su VarStore, offset, opciones, default y valor decodificado. |')
md.append('| `nvram_settings_solo_store.csv` | Solo las preguntas de variables presentes en el store NVAR. |')
md.append('| `nvram_offsets_solo_store.csv` | Tabla deduplicada por variable+offset (la más cómoda para modificar valores). |')
md.append('| `nvram_raw/<Variable>.bin` | Datos binarios crudos de cada variable. |')
md.append('')
md.append('## 6. Notas importantes\n')
md.append('- Este binario contiene el **store de valores por defecto** (`StdDefaults`). Es lo que la BIOS carga al hacer un reset de NVRAM. Los valores “en vivo” del portátil pueden diferir si el equipo ya guardó ajustes.')
md.append('- Para leer los valores reales del equipo hay que volcar su flash SPI (por ejemplo con `flashrom`, `fpt -d` o CHIPSEC) y repetir este análisis sobre ese volcado.')
md.append('- Modificar offsets a ciegas puede dejar el equipo sin arranque o romper Secure Boot. Los offsets de `nvram_offsets_solo_store.csv` están calculados sobre el cuerpo de cada variable, no sobre la imagen completa.')
md.append('- El GUID `EC87D643-EBA4-4BB5-A1E5-3F3E36B20DA9` agrupa la mayoría de variables de setup de AMI (`Setup`, `UsbSupport`, `ALCSetup`, `SdioDevConfiguration`, etc.).\n')

(OUT / 'NVAR_resumen.md').write_text('\n'.join(md), encoding='utf-8')

# copias de los IFR y del store crudo, para consulta directa
IFR_DIR = OUT / 'ifr'
IFR_DIR.mkdir(exist_ok=True)
for d in IFRS:
    name = re.sub(r'[^A-Za-z0-9._-]+', '_', d['formset_title']).strip('_') or d['formset_guid']
    shutil.copy2(d['file'], IFR_DIR / f"{name}.txt")
shutil.copy2(MAIN_IFR['file'], OUT / 'Setup_ifr.txt')
(OUT / 'nvram_store_raw.bin').write_bytes(IMG_DATA[0x803090:0x803090 + 0x2FF70])

# resumen por consola
print('Store NVAR:', STORE)
print('Contenedor:', CONTAINER['name'], CONTAINER['guid'], CONTAINER['attributes_hex'])
print('Variables:', len(NVAR_VARS))
for v in NVAR_VARS:
    print(f"  {v['name']:32s} {v['guid']}  size=0x{v['body_size']:X}")
print('IFR formsets:', len(IFRS))
print('Preguntas totales con offset:', len(q_rows))
print('Preguntas en variables del store:', len(nvar_rows))
print('Offsets únicos en el store:', len(rows))
print('Salida:', OUT)

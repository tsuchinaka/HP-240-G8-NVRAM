#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Lee las variables NVRAM vivas desde efivarfs y las cruza con las definiciones
HII/IFR extraídas del BIOS (08819.bin), generando un inventario con valores
actuales, valores por defecto de la imagen y diferencias.
"""
import os, re, csv, json, hashlib, struct
from pathlib import Path

LIVE = Path('/tmp/opencode/live_efivars')
OUT = Path('/home/tsu/Documents/HP/analisis_nvram/live')
OUT.mkdir(parents=True, exist_ok=True)
RAW_OUT = OUT / 'live_raw'
RAW_OUT.mkdir(exist_ok=True)

IFR_DIR = Path('/home/tsu/Documents/HP/analisis_nvram/ifr')
IMG_RAW = Path('/home/tsu/Documents/HP/analisis_nvram/nvram_raw')

GUID_RE = r'[0-9A-Fa-f]{8}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{4}-[0-9A-Fa-f]{12}'

# ----------------------------------------------------------------------------
# Parser IFR (mismo formato que IFRExtractor-RS)
# ----------------------------------------------------------------------------
def collapse_quoted(text):
    out, inq, esc = [], False, False
    for ch in text:
        if inq:
            if esc:
                out.append(ch); esc = False
            elif ch == '\\':
                out.append(ch); esc = True
            elif ch == '"':
                out.append(ch); inq = False
            elif ch == '\n':
                out.append('\\n')
            elif ch == '\r':
                pass
            else:
                out.append(ch)
        else:
            if ch == '"':
                inq = True; out.append(ch)
            else:
                out.append(ch)
    return ''.join(out)

def line_indent(s):
    return len(s) - len(s.lstrip(' \t'))

def parse_ifr(path):
    raw = Path(path).read_text(encoding='utf-8', errors='replace')
    text = collapse_quoted(raw)
    d = {'file': str(path), 'formset_guid': '', 'formset_title': '',
         'varstores': {}, 'forms': {}, 'questions': []}
    form_stack = []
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
        if re.match(r'^\s*End\s*$', line) and form_stack and ind <= form_stack[-1][0]:
            form_stack.pop()
            if form_stack:
                current_form_id, current_form = form_stack[-1][1], form_stack[-1][2]
            else:
                current_form_id, current_form = None, None
            last_q = None
            continue
        m = re.match(r'^\s*(OneOf|CheckBox|Numeric|String|Password|OrderedList) Prompt: "(.*?)", Help: "(.*?)", QuestionFlags: (0x[0-9A-Fa-f]+), QuestionId: (0x[0-9A-Fa-f]+), (.*)$', line)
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

# ----------------------------------------------------------------------------
# Carga de variables vivas y defaults de imagen
# ----------------------------------------------------------------------------
def read_efivar(path):
    b = Path(path).read_bytes()
    attrs = struct.unpack('<I', b[:4])[0] if len(b) >= 4 else None
    return attrs, b[4:]

live = {}
for p in LIVE.iterdir():
    if not p.is_file():
        continue
    # nombre-GUID
    m = re.match(r'^(.*)-(' + GUID_RE + r')$', p.name)
    if not m:
        continue
    name, guid = m.group(1), m.group(2)
    attrs, data = read_efivar(p)
    live[(guid.lower(), name)] = {'name': name, 'guid': guid, 'attrs': attrs, 'data': data,
                                  'file': p.name}

img = {}
for p in IMG_RAW.glob('*.bin'):
    img[p.stem] = p.read_bytes()

# Guardar cuerpos vivos limpios
for (guid, name), v in sorted(live.items(), key=lambda kv: (kv[0][1], kv[0][0])):
    (RAW_OUT / f'{name}_{guid}.bin').write_bytes(v['data'])

# ----------------------------------------------------------------------------
# Decodificación
# ----------------------------------------------------------------------------
def width_for(q):
    if q['type'] == 'CheckBox':
        return 1
    if q['type'] in ('OneOf', 'Numeric'):
        return max(1, (q['size_bits'] or 8) // 8)
    if q['type'] in ('String', 'Password'):
        return (q['max_size'] or 0) * 2
    if q['type'] == 'OrderedList':
        return max(1, (q['size_bits'] or 8) // 8)
    return 1

def decode_string(b):
    if not b:
        return ''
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
        return None, None
    w = width_for(q)
    if w == 0:
        return None, None
    raw = body[q['offset']:q['offset']+w]
    if not raw:
        return None, ''
    if q['type'] == 'OneOf':
        val = int.from_bytes(raw, 'little')
        for opt in q['options']:
            if opt['value'] == val:
                return f"{opt['text']} ({val})", raw.hex()
        return f"0x{val:X} ({val})", raw.hex()
    if q['type'] == 'CheckBox':
        val = int.from_bytes(raw, 'little')
        txt = {0: 'Disabled', 1: 'Enabled'}.get(val, f'0x{val:X}')
        return f'{txt} ({val})', raw.hex()
    if q['type'] == 'Numeric':
        val = int.from_bytes(raw, 'little')
        return f'{val} (0x{val:X})', raw.hex()
    if q['type'] == 'String':
        s = decode_string(raw)
        return s, raw.hex()
    if q['type'] == 'Password':
        return ('<establecida>' if any(raw) else '<vacía>'), raw.hex()
    if q['type'] == 'OrderedList':
        val = int.from_bytes(raw, 'little')
        return f'0x{val:X} ({val})', raw.hex()
    return None, raw.hex()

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

ifrs = [parse_ifr(p) for p in sorted(IFR_DIR.glob('*.txt'))]

rows = []
for d in ifrs:
    for q in d['questions']:
        if q['varstore_id'] is None or q['offset'] is None:
            continue
        key = (q['varstore_guid'].lower(), q['varstore_name'])
        lv = live.get(key)
        iv = img.get(q['varstore_name'])
        live_val, live_raw = decode_value(q, lv['data'] if lv else None)
        img_val, img_raw = decode_value(q, iv)
        changed = ''
        if live_raw is not None and img_raw is not None:
            changed = 'SI' if live_raw.lower() != img_raw.lower() else 'NO'
        rows.append({
            'formset': d['formset_title'], 'form': q['form'] or '',
            'tipo': q['type'], 'nombre': q['prompt'], 'ayuda': q['help'],
            'varstore': q['varstore_name'] or '', 'varstore_guid': q['varstore_guid'] or '',
            'offset': f'0x{q["offset"]:X}', 'ancho_bytes': width_for(q),
            'valor_vivo': live_val if live_val is not None else '',
            'raw_vivo': live_raw or '',
            'valor_default_imagen': img_val if img_val is not None else '',
            'raw_default_imagen': img_raw or '',
            'cambiado_vs_default': changed,
            'default_formulario': default_text(q) or '',
            'opciones': options_text(q),
            'en_efivarfs': 'SI' if lv else 'NO',
        })

FIELDS = ['formset', 'form', 'tipo', 'nombre', 'ayuda', 'varstore', 'varstore_guid',
          'offset', 'ancho_bytes', 'valor_vivo', 'raw_vivo', 'valor_default_imagen',
          'raw_default_imagen', 'cambiado_vs_default', 'default_formulario', 'opciones',
          'en_efivarfs']
with open(OUT / 'nvram_vivo_settings.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=FIELDS); w.writeheader(); w.writerows(rows)

# solo variables que existen en efivarfs
live_rows = [r for r in rows if r['en_efivarfs'] == 'SI']
with open(OUT / 'nvram_vivo_settings_solo_existentes.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=FIELDS); w.writeheader(); w.writerows(live_rows)

# offsets únicos
uniq = {}
for r in live_rows:
    key = (r['varstore_guid'], r['varstore'], r['offset'], r['ancho_bytes'])
    u = uniq.setdefault(key, {
        'varstore': r['varstore'], 'varstore_guid': r['varstore_guid'], 'offset': r['offset'],
        'ancho_bytes': r['ancho_bytes'], 'nombres': [], 'tipos': set(), 'opciones': set(),
        'valor_vivo': r['valor_vivo'], 'raw_vivo': r['raw_vivo'],
        'valor_default_imagen': r['valor_default_imagen'], 'raw_default_imagen': r['raw_default_imagen'],
        'cambiado': r['cambiado_vs_default'], 'formularios': set(), 'defaults': set(),
    })
    if r['nombre'] and r['nombre'] not in u['nombres']:
        u['nombres'].append(r['nombre'])
    u['tipos'].add(r['tipo'])
    if r['opciones']:
        u['opciones'].add(r['opciones'])
    if r['form']:
        u['formularios'].add(r['form'])
    if r['default_formulario']:
        u['defaults'].add(r['default_formulario'])
rows2 = []
for u in sorted(uniq.values(), key=lambda x: (x['varstore'], int(x['offset'], 16))):
    rows2.append({
        'varstore': u['varstore'], 'varstore_guid': u['varstore_guid'], 'offset': u['offset'],
        'ancho_bytes': u['ancho_bytes'], 'nombres': ' | '.join(u['nombres']),
        'tipos': ','.join(sorted(u['tipos'])), 'valor_vivo': u['valor_vivo'],
        'raw_vivo': u['raw_vivo'], 'valor_default_imagen': u['valor_default_imagen'],
        'raw_default_imagen': u['raw_default_imagen'], 'cambiado_vs_default': u['cambiado'],
        'default_formulario': ' | '.join(sorted(u['defaults'])),
        'opciones': ' || '.join(sorted(u['opciones'])),
        'formularios': ' | '.join(sorted(u['formularios'])),
    })
with open(OUT / 'nvram_vivo_offsets.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows2[0].keys())); w.writeheader(); w.writerows(rows2)

# variables vivas
var_rows = []
for (guid, name), v in sorted(live.items(), key=lambda kv: (kv[0][1], kv[0][0])):
    iv = img.get(name)
    var_rows.append({
        'variable': name, 'guid': guid, 'atributos': f'0x{v["attrs"]:X}' if v['attrs'] is not None else '',
        'tamano': len(v['data']), 'sha256': hashlib.sha256(v['data']).hexdigest(),
        'igual_a_default_imagen': 'SI' if iv is not None and iv == v['data'] else ('NO' if iv is not None else 'N/A'),
        'datos_hex': v['data'].hex(),
    })
with open(OUT / 'nvram_vivo_variables.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=list(var_rows[0].keys())); w.writeheader(); w.writerows(var_rows)

# resumen de diferencias por variable
summary = []
for (guid, name), v in sorted(live.items(), key=lambda kv: (kv[0][1], kv[0][0])):
    qs = [r for r in live_rows if r['varstore'] == name and r['varstore_guid'].lower() == guid]
    diffs = [r for r in qs if r['cambiado_vs_default'] == 'SI']
    uniq_offsets = {(r['offset'], r['ancho_bytes']) for r in qs}
    iv = img.get(name)
    if iv is None:
        igual = 'N/A'
    elif iv == v['data']:
        igual = 'SI'
    else:
        igual = 'NO'
    summary.append({'variable': name, 'guid': guid, 'tamano': len(v['data']),
                    'preguntas_mapeadas': len(qs), 'offsets_unicos': len(uniq_offsets),
                    'ajustes_distintos_al_default': len(diffs),
                    'igual_a_default_imagen': igual})

with open(OUT / 'nvram_vivo_resumen.csv', 'w', newline='', encoding='utf-8-sig') as fh:
    w = csv.DictWriter(fh, fieldnames=list(summary[0].keys())); w.writeheader(); w.writerows(summary)

# JSON con variables y cambios
with open(OUT / 'nvram_vivo.json', 'w', encoding='utf-8') as fh:
    json.dump({
        'variables': [{k: v for k, v in x.items() if k != 'datos_hex'} for x in var_rows],
        'resumen': summary,
        'cambios': [r for r in rows2 if r['cambiado_vs_default'] == 'SI'],
    }, fh, indent=2, ensure_ascii=False)

print('Variables vivas:', len(live))
print('Preguntas mapeadas (solo variables existentes):', len(live_rows))
print('Offsets únicos:', len(rows2))
print('Ajustes distintos al default de la imagen:', sum(1 for r in rows2 if r['cambiado_vs_default'] == 'SI'))
print('Variables de setup que difieren del default de imagen:')
for s in summary:
    if s['igual_a_default_imagen'] == 'NO' and s['preguntas_mapeadas'] > 0:
        print(f"  {s['variable']:32s} size={s['tamano']:#06x} cambios={s['ajustes_distintos_al_default']}")
print('Salida:', OUT)

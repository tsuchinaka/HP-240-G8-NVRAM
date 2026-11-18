#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Genera hp-nvram-editor/assets/catalog.json a partir de
analisis_nvram/nvram_settings_solo_store.csv (salida de extraer_nvram.py).

Reconstruye el catálogo embebido por la app Rust (src/model.rs):
- deduplica por (GUID, variable, offset, ancho);
- nombre: primera fila con nombre no vacío (o "(sin nombre)");
- formularios: unión ordenada de los form_title no vacíos unidos por " | ",
  y `form` es el primero de esa lista (o "(sin formulario)");
- si algún duplicado es OneOf, manda ese kind/opciones (p. ej. Timeout);
- min/max/step solo para Numeric; max_chars (MaxSize) solo String/Password;
- orden final por (form, offset) como el catálogo original.

Uso:
    python3 analisis_nvram/generar_catalogo.py
"""
import csv
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'analisis_nvram'
CSV_PATH = OUT / 'nvram_settings_solo_store.csv'
CATALOG_PATH = ROOT / 'hp-nvram-editor' / 'assets' / 'catalog.json'
MIRROR_PATH = OUT / 'hp-nvram-editor' / 'assets' / 'catalog.json'


def parse_options(text):
    options = []
    if not text:
        return options
    for part in text.split(';'):
        part = part.strip()
        if not part or '=' not in part:
            continue
        label, _, value = part.rpartition('=')
        value = value.strip()
        is_default = value.endswith('*')
        if is_default:
            value = value[:-1]
        try:
            ivalue = int(value, 0)
        except ValueError:
            continue
        options.append([label.strip(), ivalue, is_default])
    return options


def parse_max_chars(text):
    m = re.search(r'MaxSize=(\d+)', text or '')
    return int(m.group(1)) if m else None


def to_int_or_none(text):
    text = (text or '').strip()
    if not text:
        return None
    try:
        return int(text, 0)
    except ValueError:
        return None


def load_ifr_helps(ifr_dir):
    varstore_re = re.compile(
        r'VarStore\s+Guid:\s*([0-9A-Fa-f-]+),\s*VarStoreId:\s*(0x[0-9A-Fa-f]+),\s*Size:\s*(0x[0-9A-Fa-f]+),\s*Name:\s*"([^"]+)"'
    )
    q_re = re.compile(
        r'(?:OneOf|CheckBox|Numeric|String|Password)\s+Prompt:\s*"([^"]*)",\s*Help:\s*"([^"]*)",.*?VarStoreId:\s*(0x[0-9A-Fa-f]+),\s*VarOffset:\s*(0x[0-9A-Fa-f]+)'
    )
    by_var_off = {}
    by_prompt = {}
    if not ifr_dir.is_dir():
        return by_var_off, by_prompt
    for p in sorted(ifr_dir.glob('*.txt')):
        varstores = {}
        for line in p.read_text(encoding='utf-8', errors='replace').splitlines():
            vm = varstore_re.search(line)
            if vm:
                _, vsid, _, name = vm.groups()
                varstores[int(vsid, 16)] = name
                continue
            qm = q_re.search(line)
            if qm:
                prompt, help_txt, vsid_s, voff_s = qm.groups()
                help_txt = ' '.join(help_txt.split())
                if not help_txt or help_txt.lower() in ('n/a', 'none'):
                    continue
                vsid = int(vsid_s, 16)
                voff = int(voff_s, 16)
                if vsid in varstores:
                    by_var_off.setdefault((varstores[vsid], voff), help_txt)
                if prompt.strip():
                    by_prompt.setdefault(prompt.strip(), help_txt)
    return by_var_off, by_prompt


def main():
    csv_path = Path(sys.argv[1]) if len(sys.argv) > 1 else CSV_PATH
    catalog_path = Path(sys.argv[2]) if len(sys.argv) > 2 else CATALOG_PATH
    template_path = Path(sys.argv[3]) if len(sys.argv) > 3 else catalog_path

    template = json.loads(template_path.read_text(encoding='utf-8'))
    rows = list(csv.DictReader(open(csv_path, encoding='utf-8-sig')))
    help_by_var_off, help_by_prompt = load_ifr_helps(OUT / 'ifr')

    groups = defaultdict(list)
    for r in rows:
        key = (r['varstore_guid'], r['varstore'],
               int(r['offset'], 16), int(r['ancho_bytes']))
        groups[key].append(r)

    settings = []
    for (guid, var, offset, width), group in groups.items():
        first = group[0]
        name = next((r['nombre'].strip() for r in group if r['nombre'].strip()),
                    '(sin nombre)')
        forms = sorted({r['form_title'].strip() for r in group
                        if r['form_title'].strip()})
        form = forms[0] if forms else '(sin formulario)'
        forms_field = ' | '.join(forms)

        oneof_row = next((r for r in group if r['tipo'] == 'OneOf'), None)
        if oneof_row is not None:
            kind = 'OneOf'
            options = parse_options(oneof_row['opciones'])
        else:
            kind = first['tipo']
            options = []

        if kind == 'Numeric':
            numeric_row = next((r for r in group if r['tipo'] == 'Numeric'), first)
            min_v = to_int_or_none(numeric_row['min'])
            max_v = to_int_or_none(numeric_row['max'])
            step_v = to_int_or_none(numeric_row['step'])
        else:
            min_v = max_v = step_v = None

        max_chars = None
        if kind in ('String', 'Password'):
            max_chars = parse_max_chars(first['opciones'])

        item = {
            'var': var,
            'guid': guid,
            'offset': offset,
            'width': width,
            'kind': kind,
            'name': name,
            'form': form,
            'forms': forms_field,
            'default': (first['default'] or '').strip(),
            'options': options,
            'min': min_v,
            'max': max_v,
            'step': step_v,
            'max_chars': max_chars,
        }
        help_txt = help_by_var_off.get((var, offset)) or help_by_prompt.get(name, '')
        if help_txt:
            item['help'] = help_txt
        settings.append(item)

    settings.sort(key=lambda s: (s['form'], s['offset'], s['var']))

    catalog = {
        'format': template['format'],
        'model': template['model'],
        'board': template['board'],
        'bios': template['bios'],
        'variables': template['variables'],
        'settings': settings,
    }

    for path in {catalog_path, MIRROR_PATH}:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(catalog, ensure_ascii=False, separators=(',', ':')) + '\n',
                        encoding='utf-8')
        print(f'{path}: {len(settings)} ajustes, {len(catalog["variables"])} variables')


if __name__ == '__main__':
    main()

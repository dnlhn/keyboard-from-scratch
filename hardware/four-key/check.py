"""Check the physical pin contract against fresh KiCad XML and the candidate BOM."""
import csv
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent


def expected():
    # Physical pin order, counting from 1. A dash means an explicit NC.
    pins = {
        'U5': 'GND DECAP REFIO GND REFP REFP HALF GND AIN0 AIN1 AIN2 AIN3 '
              'GND GND GND GND ADC_P MUX_P MUX_M MUX_M GND - CS_N MOSI SCK '
              'MISO - READY RST_N 3V3 GND VBUS GND',
        'U6': 'AVDD_OK GND 3V3 - VBUS 3V3',
        'J1': '- - GND - - - - GND - - - - GND - - - - GND - - '
              'MISO CS_N GND SCK MOSI READY RST_N GND AVDD_OK - '
              '- - - - - 3V3 - GND - VBUS',
        'R5': 'CS_N 3V3', 'R6': 'RST_N 3V3', 'R7': 'SCK GND', 'R8': 'MOSI GND',
        'R9': 'MISO 3V3', 'R10': 'AVDD_OK 3V3', 'R11': 'MUX_P ADC_P',
    }
    for i in range(4):
        pins[f'U{i+1}'] = f'3V3 H{i} GND'
        pins[f'R{i+1}'] = f'H{i} AIN{i}'
    bypass = '3V3 3V3 3V3 3V3 AIN0 AIN1 AIN2 AIN3 DECAP REFIO REFP HALF 3V3 VBUS 3V3'
    for i, net in enumerate(bypass.split(), 1):
        pins[f'C{i}'] = net + ' GND'
    pads = ('H0 H1 H2 H3 MUX_P MUX_M 3V3 VBUS GND AIN0 AIN1 AIN2 AIN3 DECAP REFIO '
            'REFP HALF CS_N SCK MOSI MISO READY RST_N AVDD_OK ADC_P GND GND GND GND GND')
    for i, net in enumerate(pads.split(), 1):
        pins[f'TP{i}'] = net
    return {f'{ref}.{i}': net for ref, row in pins.items() for i, net in enumerate(row.split(), 1)}


def verify(xml):
    actual = {}
    for net in xml.findall('nets/net'):
        name = net.attrib['name'].removeprefix('/')
        for node in net.findall('node'):
            pin = node.attrib['ref'] + '.' + node.attrib['pin']
            if pin in actual:
                raise ValueError(f'Duplicate {pin}')
            if name.startswith('unconnected-'):
                if len(net.findall('node')) != 1 or 'no_connect' not in node.attrib['pintype']:
                    raise ValueError(f'Invalid open {pin}')
                actual[pin] = '-'
            else:
                actual[pin] = name
    diff = expected().items() ^ actual.items()
    if diff:
        raise ValueError(f'Pin mismatch {sorted(diff)}')
    components = {part.attrib['ref']: part for part in xml.findall('components/comp')}
    with (HERE / 'bom.csv').open() as stream:
        for row in csv.DictReader(stream):
            refs = row['references'].split()
            if len(refs) != int(row['quantity']):
                raise ValueError(row)
            for ref in refs:
                part = components.pop(ref)
                value = actual[ref + '.1'] if row['schematic_value'] == '*' else row['schematic_value']
                if part.findtext('value') != value or part.findtext('footprint') != row['footprint']:
                    raise ValueError(f'BOM mismatch {ref}')
    if components:
        raise ValueError(f'Missing BOM entries {components.keys()}')
    print(f'{len(actual)} pins, {list(actual.values()).count("-")} intentional opens, '
          f'{len(set(actual.values()) - {"-"})} nets. BOM matches.')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        output = Path(tmp) / 'net.xml'
        subprocess.run(['kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml',
                        '-o', output, HERE / 'four-key.kicad_sch'], check=True)
        verify(ET.parse(output))

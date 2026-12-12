"""KiCad 9 pcbnew check of unflipped package contacts in micrometres."""
from pathlib import Path
import os
import pcbnew

LOCAL = Path(__file__).resolve().parent / 'Bench.pretty'
STOCK = Path(os.environ.get('KICAD9_FOOTPRINT_DIR', '/usr/share/kicad/footprints'))


def pads(folder, name):
    part = pcbnew.FootprintLoad(str(folder), name)
    return sorted((p.GetNumber(), p.GetPosition().x // 1000, p.GetPosition().y // 1000,
                   p.GetSize().x // 1000, p.GetSize().y // 1000, p.GetDrillSize().x // 1000)
                  for p in part.Pads())


def check(name, actual, expected):
    if actual != sorted(expected):
        raise ValueError(f'{name} pad mismatch: {set(actual) ^ set(expected)}')
    print(name, len(actual), 'lands checked')


check('DBZ', pads(LOCAL, 'DBZ0003A'), [
    ('1', -1050, -950, 1300, 600, 0),
    ('2', -1050, 950, 1300, 600, 0),
    ('3', 1050, 0, 1300, 600, 0),
])

rhb = [('33', 0, 0, 3450, 3450, 0)]
for index in range(8):
    pos = -1750 + 500 * index
    rhb.extend([
        (str(1 + index), -2400, pos, 600, 250, 0),
        (str(9 + index), pos, 2400, 250, 600, 0),
        (str(17 + index), 2400, -pos, 600, 250, 0),
        (str(25 + index), -pos, -2400, 250, 600, 0),
    ])
for sign in (-1, 1):
    rhb.append(('33', sign * 1475, 0, 450, 450, 200))
    rhb.append(('33', 0, sign * 1475, 450, 450, 200))
    for other in (-1, 1):
        rhb.append(('', sign * 845, other * 845, 1490, 1490, 0))
check('RHB', pads(LOCAL, 'RHB0032E'), rhb)

pico = pads(STOCK / 'Module.pretty', 'RaspberryPi_Pico_Common_THT')
headers = []
for row in range(20):
    headers.append((str(row + 1), 0, 2540 * row))
    headers.append((str(40 - row), 17780, 2540 * row))
check('Pico 2', [p[:3] for p in pico], headers)
dbv = pads(STOCK / 'Package_TO_SOT_SMD.pretty', 'SOT-23-6')
check('DBV', [(n, x > 0, y) for n, x, y, *_ in dbv],
      [(str(i + 1), i >= 3, y) for i, y in enumerate([-950, 0, 950, 950, 0, -950])])

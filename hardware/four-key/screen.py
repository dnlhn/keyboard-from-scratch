"""Screen one key's stationary paired captures. See BENCH.md for the CSV contract."""
import csv
import math
import statistics as stats
import sys
from array import array
from itertools import groupby, pairwise


def summarize(rows):
    times = [int(r['aperture_ns']) for r in rows]
    codes = [int(r['second']) for r in rows]
    if len(codes) < 1000 or any(b <= a for a, b in pairwise(times)):
        raise ValueError('Need 1000 or more ordered pairs per stop')
    for row in rows:
        if not row["sample"] or not row["condition"] or int(row["key"]) not in range(4):
            raise ValueError("Missing identity or invalid channel")
        if not math.isfinite(float(row['temp_c'])):
            raise ValueError('Invalid temperature')
        if not all(0 < int(row[k]) < 65535 for k in ('first', 'second', 'settled')):
            raise ValueError('ADC endpoint or invalid code')
        if not 4500 <= float(row['avdd_mv']) <= 5500 or not 3000 <= float(row['vcc_mv']) <= 3630:
            raise ValueError('Rail outside operating range')
    return (stats.mean(codes), stats.stdev(b - a for a, b in pairwise(codes)),
            abs(stats.mean(code - int(r['settled']) for code, r in zip(codes, rows))),
            abs(stats.mean(int(r['first']) - int(r['settled']) for r in rows)),
            [b - a for a, b in pairwise(times)])


def stop(row):
    group = (row['condition'], row['direction'], int(row['neighbors']))
    return group, int(row['position_um'])


def screen(rows):
    data = {}
    identity = set()
    intervals = array('Q')
    noise = settling = neighbor = drift = first_offset = 0
    for key, records in groupby(rows, stop):
        if key in data:
            raise ValueError('Keep each stop contiguous, give repeats unique condition IDs')
        samples = list(records)
        identity.update((r['sample'], r['key'], r['gap_um']) for r in samples)
        mean, sigma, offset, first, gaps = summarize(samples)
        data[key] = mean
        noise = max(noise, sigma)
        settling = max(settling, offset)
        first_offset = max(first_offset, first)
        intervals.extend(gaps)
    if len(identity) != 1:
        raise ValueError('Supply exactly one sample, key and gap')
    positions = sorted({p for _, p in data})
    conditions = {g[0] for g, _ in data}
    if positions[0] != 0 or not 3300 <= positions[-1] <= 3700:
        raise ValueError('Check measured travel against the KS-33D limits')
    if not set(range(0, positions[-1], 200)).issubset(positions) or positions[-1] - 200 not in positions:
        raise ValueError('Include the 200 um grid and the final 200 um window')
    groups = {(c, d, n) for c in conditions for d in ('down', 'up') for n in range(8)}
    if 'baseline' not in conditions or data.keys() != {(g, p) for g in groups for p in positions}:
        raise ValueError('Need baseline and complete sweeps for both directions and masks 0..7')
    base = ('baseline', 'down', 0)
    sign = 1 if data[base, positions[-1]] > data[base, 0] else -1
    for (cond, direction, mask), p in data:
        quiet = data[(cond, direction, 0), p]
        neighbor = max(neighbor, abs(data[(cond, direction, mask), p] - quiet))
        drift = max(drift, abs(quiet - data[base, p]))
    for g in groups:
        if any(sign * (data[g, b] - data[g, a]) <= 0 for a, b in pairwise(positions)):
            raise ValueError(f'Non-monotone mean in {g}')
    step = min(sign * (data[g, p + 200] - data[g, p])
               for g in groups for p in positions if p + 200 in positions)
    budget = 6 * noise + neighbor + settling + drift
    intervals = sorted(intervals)
    print(f'Worst absolute mean first-to-settled offset={first_offset:.3f} counts')
    print(f'{identity.pop()} conditions={sorted(conditions)}')
    print(f'step={step:.3f} budget={budget:.3f} counts '
          f'(sigma_diff={noise:.3f} neighbor={neighbor:.3f} settling={settling:.3f} drift={drift:.3f})')
    print(f'Intervals ns mean={stats.mean(intervals):.1f} '
          f'p99={intervals[math.ceil(.99 * len(intervals)) - 1]} max={intervals[-1]} '
          f'over_250us={sum(t > 250000 for t in intervals)}')
    if conditions == {'baseline'}:
        print('Baseline only. Environmental drift testing still required.')
    if step <= budget:
        raise ValueError('Insufficient local step margin')
    print('Baseline knots (um, code)', [(p, round(data[base, p], 2)) for p in positions])


if __name__ == '__main__':
    with open(sys.argv[1], newline='') as stream:
        screen(csv.DictReader(stream))

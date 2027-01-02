import re, collections
cells = {}
for l in open('tables.txt'):
    if l.startswith('CELL '):
        parts = [p.strip() for p in l[5:].split('|')]
        rng, name, comp = parts[0].split()
        cells[(rng, name, comp, parts[1])] = (parts[2], parts[3][3:], parts[4].split()[1], parts[6])
def cell(k):
    mean, se, _, mark = cells[k]
    return f"{mean}{'*' if mark == 'FAIL' else ''} ({se})"
print("| division | gap | matches | today (SE) | refitted (SE) |\n|---|---|---|---|---|")
for comp in ['pooled', 'eng-d1', 'eng-d2', 'pt-d1']:
    for band in (['all'] if comp != 'pooled' else []) + ['< -4', '-4 to -1.5', '-1.5 to 1.5', '1.5 to 4', '>= 4']:
        k = ('33-40', 'today', comp, band)
        print(f"| {comp} | {band} | {cells[k][2]} | {cell(k)} | {cell(('33-40', 'fitted', comp, band))} |")
for rng in ['33-40', '21-32']:
    for name in ['today', 'fitted']:
        div = [k for k in cells if k[:2] == (rng, name) and k[2] != 'pooled' and k[3] != 'all']
        pool = [k for k in cells if k[:2] == (rng, name) and k[2] == 'pooled']
        print('COUNT', rng, name, 'division x band fail', sum(cells[k][3] == 'FAIL' for k in div), 'of', len(div),
              '| pooled band fail', sum(cells[k][3] == 'FAIL' for k in pool), 'of', len(pool))

import re
p = 'docs/pages/functions.md'
t = open(p, encoding='utf-8').read()
for n in ['rayleigh_range_batch', 'divergence_half_angle_batch', 'batch_kernel']:
    i = t.index('\n## ' + n + '\n')
    j = t.find('\n## ', i + 5)
    j = len(t) if j < 0 else j
    s = t[i:j]
    m = re.search(r'\n\*\*Availability:\*\*[^\n]*', s)
    if not m:
        print('no avail', n)
        continue
    av = m.group(0)
    s = s.replace(av, '', 1).rstrip('\n') + '\n'
    s = re.sub(r'(\n\*\*In plain words:\*\*[^\n]*)\n', lambda k: k.group(1) + av + '\n', s, count=1)
    t = t[:i] + s + t[j:]
open(p, 'w', encoding='utf-8').write(t)

import json,collections
from pathlib import Path
R=Path('Technical'); d=json.load(open('tools.json'))
P=json.load(open('../params.json')); P={s:(v['params'] if isinstance(v,dict) else v) for s,v in P.items()}
old=json.load(open(R/'docs/tools.json'))
def cells(t,m):   # architect's page 1
    o=next(x for x in old['tools'] if x['tool']==t); m0={('modulation','shaper'):'drawn',('ducker','volume'):'whole',('gate','volume'):'whole'}.get((t,m),m)
    return {f['to'][m0] for f in o['first_eight'] if m0 in f.get('to',{})}
rows=[]
for t in d['tools']:
    if t['shape']!='modes': continue
    for m in t['modes']:
        s=m['from']; b=json.load(open(R/'plugins'/s/'presets.json'))['presets']; c=collections.Counter()
        for p in b: c.update(i for i in p['values'] if not i[-2:].isdigit() or i[0] not in 'pfa')
        tot=sum(c.values()); f=lambda ids: round(100*sum(c[i] for i in ids)/tot)
        new={q['to'][m['mode']] for q in t['slots'][:8] if m['mode'] in q['to']}; p2={q['to'][m['mode']] for q in t['slots'][:16] if m['mode'] in q['to'] and q['id']!='mode'}
        rows.append((t['tool'],m['mode'],f([p['id'] for p in P[s][:8]]),f(cells(t['tool'],m['mode'])) if 'first_eight' in old['tools'][0] else 0,f(new),f(p2)))
        idle=sum(1 for q in t['slots'] if m['mode'] not in q['to'] and m['mode'] not in q.get('planned',[])); rows[-1]+=(idle,len(t['slots']))
for r in rows: print('%-14s %-13s old %3d  first plan %3d  now %3d  with page 2 %3d  idle %d of %d'%r)
import statistics as S
print('mean',*(round(S.mean(r[k] for r in rows)) for k in(2,3,4,5)))
print('worse than 45 on p1',[(r[0],r[1],r[4]) for r in rows if r[4]<50])

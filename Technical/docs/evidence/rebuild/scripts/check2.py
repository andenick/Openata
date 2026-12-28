import json,re,collections,sys
from pathlib import Path
R=Path('Technical')
d=json.load(open(sys.argv[1] if len(sys.argv)>1 else R/'docs/tools.json')); T=d['tools']
P=json.load(open(R/'docs/evidence/rebuild/params.json')); P={s:(v['params'] if isinstance(v,dict) else v) for s,v in P.items()}
folders={p.name for p in (R/'plugins').iterdir() if p.is_dir()}; mf={p.name for p in (R/'m4l/devices').iterdir() if p.is_dir()}
fail=[]
def once(got,want,what):
    c=collections.Counter(got); ok=set(got)==want and max(c.values())==1
    print(f'{what}: {len(want)} folders, {len(got)} sources, {"each exactly once" if ok else "WRONG"}'); 
    if not ok: fail.append((what,set(got)^want,[k for k,v in c.items() if v>1]))
once([m['from'] for t in T for m in t['modes'] if m['from']],folders,'plugins'); once([x['from'] for x in d['devices']],mf,'Max devices')
c=collections.Counter
print('tools',len(T),dict(c(t['kind'] for t in T)),dict(c(t['shape'] for t in T)),'| modes',{s:sum(len(t['modes']) for t in T if t['shape']==s) for s in('modes','new','chain','single')},'| with a Mode control',sum(any(q['id']=='mode' for q in t['slots']) for t in T))
n={t['tool']:len(t['slots']) for t in T}; print('host controls',sum(n.values()),'max',max((v,k) for k,v in n.items()),'over 63',{k:v for k,v in n.items() if v>63},'planned',sum(bool(q.get('planned')) for t in T for q in t['slots']))
print('free',{k:63-v for k,v in n.items()})
wo=c(); named=0; decoy=[];friend=[];empty=[];live={};kinds=c(); shared=0; liveonpage=collections.OrderedDict(); p1own=p1all=0
for t in T:
    names=[q['name'] for q in t['slots']]
    dup=[k for k,v in c(x.lower() for x in names).items() if v>1]; lng=[x for x in names if len(x)>16]
    if dup or lng: fail.append((t['tool'],'names',dup,lng))
    if len({q['id'] for q in t['slots']})!=len(t['slots']): fail.append((t['tool'],'slot ids',[k for k,v in c(q['id'] for q in t['slots']).items() if v>1]))
    if len(t['slots'])>63 and t['tool']!='groovebox' or len(t['slots'])>64: fail.append((t['tool'],'too many'))
    if any(q['id']=='mode' for q in t['slots']) and t['slots'][8]['id']!='mode': fail.append((t['tool'],'mode place'))
    if t['shape'] in('modes','single'):
        for m in t['modes']:
            s=m['from']; own={p['id']:p['name'] for p in P[s]}; w=m.get('window_only',[]); wo[s]+=len(w)
            got=[q['to'][m['mode']] for q in t['slots'] if q['to'].get(m['mode'],'(mode)')!='(mode)']
            if c(got+w)!=c(list(own)): fail.append((t['tool'],s,'controls',c(got+w)-c(list(own)),c(list(own))-c(got+w)))
            for k,q in enumerate(t['slots']):
                x=q['to'].get(m['mode']) or ('+' if m['mode'] in q.get('planned',[]) else None)
                sn={z['to'].get(m['mode']):z['name'] for z in t['slots']}; same=[i for i,a in own.items() if a.lower()==q['name'].lower() and i!=x and not (sn.get(i,'')!=a and sn.get(i,'').lower().endswith(a.lower()))]
                if x is None and same: decoy.append((t['tool'],m['mode'],k+1,q['name'],same))
                if x not in(None,'+','(mode)') and same: friend.append((t['tool'],m['mode'],k+1,q['name'],'is',x,'but has',same))
            lv=[k for k,q in enumerate(t['slots']) if m['mode'] in q['to'] or m['mode'] in q.get('planned',[])]
            pg=[sum(k//8==p for k in lv) for p in range(max(lv)//8+1)]; liveonpage[t['tool']+'/'+m['mode']]=pg
            if 0 in pg: empty.append((t['tool'],m['mode'],pg))
    for q in t['slots']:
        if t['shape']=='modes' and len(q['to'])>1 and q['id']!='mode': shared+=1; kinds[q['kind']]+=1
print('window only',sum(wo.values()),{k:v for k,v in wo.items() if v}, 'chains',{m['from']:len(m['window_only']) for t in T if t['shape']=='chain' for m in t['modes'] if 'window_only' in m})
print('slots shared by modes',shared,dict(kinds))
print('DECOYS',decoy);print('SAME NAME ELSEWHERE',friend);print('EMPTY PAGES',empty)
print('live knobs per page:'); 
for k,v in liveonpage.items():
    if k.split('/')[0] in {t['tool'] for t in T if t['shape']=='modes'}: print('  ',k,v)
tot=0
for t in T:
    for m in t['modes']:
        s=m['from']
        if not s: continue
        own={p['id'] for p in P[s]}; w=set(m.get('window_only',[]))
        if t['shape']=='chain':
            g=set()
            for q in t['slots']:
                for part in q['was'].split(';'):
                    z=re.match(r'\s*(\w+)(?: (\w+))? \d+/\d+',part)
                    if z and z[1]==s: g.add(z[2] or q['id'])
        else: g={q['to'].get(m['mode']) for q in t['slots']}
        if (g|w)&own!=own: fail.append((t['tool'],s,'no place',own-g-w))
        tot+=len(own)
print('old controls with a place',tot)
cells=[(t['tool'],m['mode'],q) for t in T if t['shape']=='modes' for m in t['modes'] for q in t['slots'][:8]]
idle=[(a,b,q['name']) for a,b,q in cells if b not in q['to'] and b not in q.get('planned',[])]
print('page 1 cells',len(cells),'idle',len(idle),c((a,b) for a,b,_ in idle).most_common())
own=0;tot=0
for a,b,q in cells:
    if b in q['to']:
        s=next(m['from'] for t in T if t['tool']==a for m in t['modes'] if m['mode']==b); tot+=1; own+=next(p['name'] for p in P[s] if p['id']==q['to'][b]).lower()==q['name'].lower()
print('live cells',tot,'with the own name of the control',own)
# presets
ids=c();bank=ess=0; of={}
for t in T:
    for m in t['modes']:
        s=m['from']
        if not s: continue
        of[s]=t['tool']; b=[x['name'] for x in json.load(open(R/'plugins'/s/'presets.json'))['presets']]; e=re.findall(r'Preset \{\s*name: "([^"]+)"',''.join(f.read_text() for f in (R/'plugins'/s/'src').glob('*.rs')))
        bank+=len(b);ess+=len(e); t['_n']=t.get('_n',0)+len(b)+len(e)
        ids.update((t['tool'],m['mode'],x) for x in b+e)
print('presets',bank,'+',ess,'=',bank+ess,'unique ids',len(ids),'names twice in a tool',sorted(k for k,v in c((a,x) for a,_,x in ids).items() if v>1),'chains',{t['tool']:t['_n'] for t in T if t['shape']=='chain'})
K=json.load(open(R/'crates/ct-kits/kits.json'))['kits']; refs=[q for k in K for tr in k['tracks'] for q in tr['chain']]
miss=[q for q in refs if not any(k[2]==q.split(': ',1)[1] and k[0]==of.get(q.split(': ')[0]) for k in ids)]
print('kits',len(K),'tracks',sum(len(k['tracks']) for k in K),'entries',len(refs),'not found',miss)
sc=[(k['name'],tr['track'],tr['sidechain']) for k in K for tr in k['tracks'] if tr.get('sidechain')]; print('kit sidechains',sc)
r=d['racks']; print('racks',len(r),'names twice',[k for k,v in c(x['name'] for x in r).items() if v>1],'mode racks',len({(x['tool'],x['mode']) for x in r if 'mode' in x}),'tools without a rack',{t['tool'] for t in T}-{x['tool'] for x in r},'macro names too long',[k for x in r for k in x['macros'] if len(k)>16])
allm={(t['tool'],m['mode']) for t in T if t['shape'] in('modes','new') for m in t['modes']}; print('modes without rack',allm-{(x['tool'],x.get('mode')) for x in r})
f=[x['folder'] for x in d['devices'] if not x['merge_into']]; print('Max devices after',len(set(f)),'Lite',sum(x.endswith('-lite') for x in f))
e=[m['engine'] for t in T for m in t['modes']]; print('engine folders',len(e),len(set(e)),'sidechain modes',sum(bool(m.get('sidechain')) for t in T for m in t['modes']))
print('FAIL' if fail or decoy or empty or friend else 'ALL OK',*fail,sep='\n  ')
bad=[]
for a,b,q in cells:
    x=q['to'].get(b)
    if not x: continue
    s=next(m['from'] for t in T if t['tool']==a for m in t['modes'] if m['mode']==b); p=next(p for p in P[s] if p['id']==x)
    if q['name'].lower()!=p['name'].lower() and (p['kind']=='toggle' or re.search('ceiling|threshold|guard|gate|freeze|stop|hold',p['name'].lower())): bad.append((a,b,q['name'],'->',p['name'],p['kind']))
print('switch, ceiling or threshold behind another name on page 1:',bad)

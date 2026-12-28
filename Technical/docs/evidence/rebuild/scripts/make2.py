import json,re,collections,sys
from pathlib import Path
import base
from base import M,DETAIL,ALIAS
from tables import P12,FIRST,PLANNED_OUTPUT,SNAMES
from extra import *
R=Path('Technical'); REP=Path('(temporary folder)')
P=json.load(open('../params.json')); P={s:(v['params'] if isinstance(v,dict) else v) for s,v in P.items()}
PI={s:{p['id']:p for p in v} for s,v in P.items()}
SRC={}
def src(s):
    if s not in SRC: SRC[s]=''.join(f.read_text() for f in sorted((R/'plugins'/s/'src').glob('*.rs')))
    return SRC[s]
def steps(s,p):
    b=p['body']
    if p['kind']=='toggle': return 2
    if p['kind']=='choice':
        m=re.search(r'&\[(.*?)\]',b,re.S)
        if m: return len(re.findall(r'"[^"]*"',m[1]))
        a=re.match(r'P::choice\("[^"]*",\s*"[^"]*",\s*&?([\w:]+)',b); k=a[1].split('::')[-1]
        d=re.search(r'(?:const|static) '+k+r'\b[^=]*=\s*(&?\[.*?\]);',src(s),re.S)
        if d: 
            n=len(re.findall(r'"[^"]*"',d[1]))
            if n: return n
        return -1
    if p['kind'] in('sync',): return 21
    return 0          # smooth or whole numbers
def ikind(s,i): return 'list' if steps(s,PI[s][i]) else 'smooth'
use={}
for s in P:
    b=json.load(open(R/'plugins'/s/'presets.json'))['presets']; c=collections.Counter()
    for p in b: c.update(p['values'].keys())
    use[s]=c
def build(slug,t):
    ms=t['modes']; S=[m[3] for m in ms]; d=P12[slug]; win=t['window']; mid=[MODENAMES.get((slug,m[0]),(m[0],m[1]))[0] for m in ms]
    done=[set(win.get(s,[])) for s in S]; slots=[]
    al=[{**ALIAS.get(s,{})} for s in S]
    def add(name,ids,sid=None):
        to={};rev=[];pl=[]
        for i,x in enumerate(ids):
            if x=='-' : continue
            if x=='+': assert 'output' not in PI[S[i]],(slug,name); pl.append(mid[i]); continue
            if x[0]=='~': x=x[1:]; rev.append(mid[i])
            assert x in PI[S[i]],(slug,name,S[i],x); assert x not in done[i],(slug,name,S[i],x,'twice'); done[i].add(x); to[mid[i]]=x
        assert to or pl,(slug,name)
        sl=re.sub(r'[^a-z0-9]+','_',name.lower()).strip('_'); e={'id':sl if not sid or any(q['id']==sid for q in slots) else sid,'name':name,'to':to}
        if rev: e['reversed']=rev
        if pl: e['planned']=pl
        slots.append(e)
    def rows(txt):
        for l in filter(None,txt.splitlines()):
            n,x=l.split('|')
            if x[0]=='=': x=' '.join(x[1:] if x[1:] in PI[s] and x[1:] not in done[i] else '-' for i,s in enumerate(S))
            add(n,x.split())
    rows(d['p1']); assert len(slots)==8
    slots.append({'id':'mode','name':'Mode','to':{m:'(mode)' for m in mid}})
    rows(d['p2']); assert len(slots)==16,(slug,len(slots))
    if d['more']=='DETAIL':
        for k in range(8):
            ids=[DETAIL[s][k] if len(DETAIL[s])>k else '-' for s in S]; add(f'Detail {k+1}',ids)
    # rows that are left: by id, or by alias
    left=collections.OrderedDict()
    for i,s in enumerate(S):
        for p in P[s]:
            if p['id'] in done[i]: continue
            k=al[i].get(p['id'],p['id'])
            if slug in('modulation',) and re.fullmatch(r'drawn_\d+|p\d\d',k): pass
            left.setdefault(k,['-']*len(S))[i]=p['id']
    # split a row whose kinds differ, if room (never for the two role synths)
    items=[]
    for k,ids in left.items():
        n=d['names'].get(k)
        if not n: i=next(i for i,x in enumerate(ids) if x!='-'); n=PI[S[i]][ids[i]]['name']
        items.append((k,n,ids))
    touch=[x for x in items if x[0] in('press_to','press','slide_to','slide')]
    order=touch+sorted([x for x in items if x not in touch and sum(y!='-' for y in x[2])>1],key=lambda x:-sum(use[S[i]][y]/max(1,1) for i,y in enumerate(x[2]) if y!='-'))
    own=[[x for x in items if x not in order and x[2][i]!='-' and next(j for j,y in enumerate(x[2]) if y!='-')==i] for i in range(len(S))]
    def remaining(i,seq,own): return sum(x[2][i]!='-' for x in seq)+len(own[i])
    if d['order']:
        by={x[0]:x for x in items}; assert set(d['order'])==set(by),(slug,set(d['order'])^set(by))
        for k in d['order']: add(by[k][1],by[k][2],k)
        order=[]; own=[[] for _ in S]
    seq=list(order)
    while seq or any(own):
        page=[]
        while seq and len(page)<8: page.append(seq.pop(0))
        # modes that need a live knob on this page because they go on later
        while len(page)<8 and any(own):
            act=[i for i in range(len(S)) if own[i]]
            lead=[sum(x[2][i]!='-' for x in page) for i in range(len(S))]
            free=8-len(page)
            # first give each unfinished mode without a live knob one, then to the one with most left in groups
            need=[i for i in act if lead[i]==0]
            i=(sorted(need,key=lambda i:-len(own[i])) or sorted(act,key=lambda i:lead[i]/len(own[i])))[0]
            page.append(own[i].pop(0))
        # keep the same mode together on the page
        def key(x):
            live=[i for i,y in enumerate(x[2]) if y!='-']; return (0 if len(live)>1 or x in touch else 1, live[0] if len(live)==1 else -1)
        page=sorted(page,key=key)
        for k,n,ids in page: add(n,ids,k)
    for i,s in enumerate(S): assert done[i]=={p['id'] for p in P[s]},(s,{p['id'] for p in P[s]}-done[i])
    return slots,mid
def table3(sec):   # control list of a chain from report 3
    txt=(REP/'3_effects_tone_dynamics.md').read_text(); u=re.search(rf'^## {sec}\. .*?(?=^## \d)',txt,re.S|re.M)[0]; out=[]
    for l in u.splitlines():
        m=re.match(r'\| (\d+) \| ([^(|]+?) \(`(\w+)`\) \| (.*?) \| (.*?) \| (.*?) \| (.*?) \|',l)
        if m: out.append(dict(id=m[3],name=m[2],range=m[4],start=m[5],stage=m[6],was=m[7]))
    return out
def sampler():
    txt=(REP/'2_instruments.md').read_text(); u=re.search(r'### 5\.3 .*?(?=^### 5\.4)',txt,re.S|re.M)[0]; out=[]
    for l in u.splitlines():
        m=re.match(r'\| (\d) ([^|]+?) \| (.*) \|$',l)
        if not m: continue
        for c in m[3].split(' · '):
            q=re.match(r'([^(]+?)(?: \((.*)\))?$',c.strip()); g=re.search(r'\[(\w+)\]',m[2])
            out.append(dict(id=re.sub(r'[^a-z0-9]+','_',q[1].lower()),name=q[1],range=q[2] or '0-100 %',only=g and g[1].lower(),page=int(m[1])))
    return out
def reorder(lst,firsts):
    by={x['id']:x for x in lst}; a=[by[i] for i in firsts]; return a+[x for x in lst if x['id'] not in firsts]
tools=[]
for slug,t in base.T.items():
    ms=t['modes']; planned=PLANNED_MODES.get(slug,[]); shape=t['shape']
    e=dict(tool=slug,name=t['name'],host_name='Openata '+t['name'],id='org.openata.'+slug,kind=t['kind'],shape=shape,vst3=t['vst3'],about=ABOUT[slug])
    if shape=='modes': slots,mid=build(slug,t)
    elif shape=='single':
        s=ms[0][3]; mid=['main']; ids=[p['id'] for p in P[s]]; f=FIRST.get(slug,'').split(); 
        order=f+[i for i in ids if i not in f]; slots=[]
        for i in order:
            if i=='MODE': slots.append({'id':'mode','name':'Mode','to':{'main':'(mode)'}}); continue
            if i=='+output': slots.append({'id':'output','name':'Output','to':{},'planned':['main']}); continue
            slots.append({'id':{'groovebox':'sequencer','de-esser':'turns_down'}[slug] if i=='mode' else i,'name':SNAMES.get(slug,{}).get(i,PI[s][i]['name']),'to':{'main':i}})
        assert len([x for x in slots if x['to'].get('main') not in(None,'(mode)')])==len(ids)
        if slug in PLANNED_OUTPUT: slots.append({'id':'output','name':'Output','to':{},'planned':['main']})
    elif slug=='sampler':
        mid=['keys','slices']; L={x['id']:x for x in sampler()}; assert len(L)==59
        o='start length pitch stretch cutoff converter_amount release space mode press_to press_depth slide_to slide_depth repeat swing level stretch_by cycle fit_to_song on_release reverse loop loop_start loop_length cut_by sensitivity parts slice_plays first_pad shuffle slice_fade choke filter_type resonance filter_env filter_decay key_follow attack decay sustain converter converter_rate converter_drive hiss wobble drift width velocity play glide tune recording spacing chord inversion chord_spread strum one_take_per_key tape_end'.split()
        assert set(o)==set(L),set(o)^set(L); slots=[]
        for i in o:
            x=L[i]; to={m:i for m in mid if x['only'] in(None,m)}; 
            if i=='mode': to={m:'(mode)' for m in mid}
            slots.append({'id':i,'name':{'converter_amount':'Character'}.get(i,x['name']),'to':to,'range':x['range']})
    else:
        mid=[m[0] for m in ms]; L=table3({'eq':4,'guitar-fx':3,'utility':12}[slug])
        if slug=='eq': L=reorder(L,'low_freq low_gain lowmid_freq lowmid_gain highmid_freq highmid_gain high_freq high_gain low_type lowmid_type highmid_type high_type low_q lowmid_q highmid_q high_q'.split()); o=[x['id'] for x in L]; th=['low_dyn','lowmid_dyn','highmid_dyn','high_dyn']; L=[x for x in L if x['id'] not in th]; k=next(i for i,x in enumerate(L) if x['id']=='low_thresh'); L[k:k]=[x for x in table3(4) if x['id'] in th]
        if slug=='guitar-fx': L=reorder(L,'amp gain pedal_drive bass middle treble delay reverb cabinet presence master sag tight modulation output mix'.split())
        if slug=='utility': L=reorder(L,'output width balance mono_below tighten sub harmonics listen'.split())
        slots=[dict(x,name={'utility':{'output':'Gain'}}.get(slug,{}).get(x['id'],x['name'])) for x in L]
    # kinds
    for q in slots:
        if q['id']=='mode': q['kind']='list'; q['steps']=16 if len(ms)>5 else 8; continue
        if 'range' in q: 
            r=q['range']; q['kind']='list' if ' / ' in r or 'note length' in r or re.search(r'choices|spare|, .*, |off/on|\w \+ \w',r) or r in('Itself, To the end',) else 'smooth'; continue
        ks=[(ikind(s,q['to'][m]),steps(s,PI[s][q['to'][m]])) for m,s in zip(mid,[x[3] for x in ms]) if m in q['to']]
        if not ks: q['kind']='smooth'; continue
        k={a for a,_ in ks}; n={b for _,b in ks}
        if k=={'smooth'}: q['kind']='smooth'
        elif k=={'list'} and len(n)==1: q['kind']='list'; q['steps']=n.pop()
        elif k=={'list'}: q['kind']='lists'; q['steps']=[b for _,b in ks]
        else: q['kind']='mixed'
    lat=LAT.get(slug); L=[]
    for i,m in enumerate(ms):
        x={'mode':mid[i],'name':MODENAMES.get((slug,m[0]),(0,m[1]))[1],'from':m[3],'engine':m[2]}
        if m[3] in SIDE: x['sidechain']=True
        if (slug,m[0]) in NO_REPLAY: x['replay_held']=False
        if lat and lat[i]: x['latency']=lat[i]
        w=t['window'].get(m[3])
        if w: x['window_only']=w
        L.append(x)
    if slug=='groovebox': L[0].pop('window_only',None)
    e['modes']=L
    if planned: e['planned_modes']=planned
    if any(q['id']=='mode' for q in slots):
        eq=len({tuple(x.get('latency',[None])) for x in L})==1 and all(x.get('latency',[0,0])[0]==x.get('latency',[0,0])[-1] for x in L)
        e['mode_automation']=eq
    if slug=='reverb':
        q=next(q for q in slots if q['id']=='mix'); b={re.match(r'P::pct',PI[s][q['to'][m]]['body']) is not None for m,s in zip(mid,[x[3] for x in ms])}; assert b=={True}; q['one_value']=True
    e['search']=t['search']; e['slots']=slots; tools.append(e)
T={t['tool']:t for t in tools}
def ctl(t,m,i):   # own name of a control
    s=next((x['from'] for x in t['modes'] if x['mode']==m),None)
    if s and i in PI[s]: return PI[s][i]['name']
    return next(q['name'] for q in t['slots'] if q['id']==i)
racks=[]
for l in RACKS:
    a=l.split('|'); w=a[0].split(); t=T[w[0]]; m=w[1] if len(w)>1 else None
    if m: m=MODENAMES.get((w[0],m),(m,))[0]
    ids=(a[2] if len(a)>2 else '').split()
    if not ids: ids=[(q['to'].get(m or 'main') if 'to' in q else None) or q['id'] for q in t['slots'][:8]]
    assert len(ids)==8 and len(set(ids))==8,(l,ids)
    src_=next((x['from'] for x in t['modes'] if x['mode']==(m or 'main')),None)
    if src_ :
        for i in ids: assert i in PI[src_],(l,i)
    # the macro must be reachable: control has a host slot
    if t['shape'] in('modes','single'):
        for i in ids: assert any(q['to'].get(m or 'main')==i for q in t['slots']),(l,i,'has no host slot')
    r={'name':a[1]+' (Openata)','tool':w[0]}
    if m: r['mode']=m
    r['macros']={ctl(t,m or 'main',i):i for i in ids}; assert len(r['macros'])==8,(l,r)
    if len(a)>3:
        assert a[3] in json.dumps(json.load(open(R/'plugins'/src_/'presets.json')))+src(src_),l; r['start_from']=a[3]
    racks.append(r)
dev=[]
for k,v in M.items():
    tgt=k if isinstance(v,tuple) else v; f=M[tgt]
    dev.append({'from':k,'name':f[1],'host_name':'Openata '+f[1],'merge_into':None if tgt==k else tgt,'folder':f[0],'tool':f[2] or None})
doc={'note':'Map of the rebuild, explained in REBUILD.md. Sources are the old plugin slugs (modes[].from) and the Max device folders (devices[].from).',
'fields':{'shape':'modes: one of them sounds at a time. chain: the entries under modes are stages that all run, in this order. single: one old plugin. new: nothing exists yet',
 'slots':'the host controls in their final order; eight make a page, the first eight are the macros. Permanent numbers are given in this order by the script of wave 3 (Mode is always 990)',
 'to':'old control id per mode; a missing mode has an idle knob','reversed':'modes in which the knob runs backwards','planned':'modes that get this control in the sweep, before the first release',
 'kind':'smooth; list (all targets have the same number of entries, given in steps, before spare places are added); lists (lists of different length) and mixed (list in one mode, smooth in another) are offered to the host as 0 to 1',
 'one_value':'the same value in every mode. All other values belong to their mode',
 'range, start, stage, was':'chains and Sampler: designed controls; was = old plugin and id, with the number of presets that set it',
 'latency':'smallest and largest number of samples the mode can ask for at 48 kHz; missing = not measured. The start value is in Outputs/performance/load.csv',
 'mode_automation':'false where the latency can change with the mode','replay_held':'false: keys that are held are not struck again after a change of mode',
 'window_only':'control ids that hosts do not see','planned_modes':'working titles; the Mode control stands from the first release',
 'racks':'start Racks: name in the browser, and the eight macros with the name of the control in that mode','drum_racks':'Racks that lie on drum pads; one is saved by hand in Live as the pattern',
 'merge_into':'the device folder that takes this one in, or null'},
'suite':'Openata','mode_control':{'number':990,'position':9,'places':{'up to 5 modes':8,'6 or more':16}},'tools':tools,'racks':racks,
'drum_racks':[{'name':'Drum Kit Rack (Openata)','tool':'drum-kit'},{'name':'Hand Drums Rack (Openata)','tool':'hand-drums'},{'name':'Sample Slices Rack (Openata)','tool':'sampler','mode':'slices'},{'name':'Drum Kit Lite Rack (Openata)','device':'drum-kit-lite'}],'devices':dev}
def dump(doc):
    c=lambda x: json.dumps(x,ensure_ascii=False)
    o=['{']; ks=list(doc)
    for n,k in enumerate(ks):
        end=',' if n<len(ks)-1 else ''
        if k=='tools':
            o.append('"tools": [')
            for a,t in enumerate(doc['tools']):
                o.append(' {')
                kk=list(t)
                for b,j in enumerate(kk):
                    e2=',' if b<len(kk)-1 else ''
                    if j in('modes','slots'):
                        o.append(f'  "{j}": ['); o+= [ '   '+c(x)+(',' if y<len(t[j])-1 else '') for y,x in enumerate(t[j])]; o.append('  ]'+e2)
                    else: o.append(f'  "{j}": {c(t[j])}{e2}')
                o.append(' }'+(',' if a<len(doc['tools'])-1 else ''))
            o.append(']'+end)
        elif isinstance(doc[k],list):
            o.append(f'"{k}": ['); o+=[' '+c(x)+(',' if y<len(doc[k])-1 else '') for y,x in enumerate(doc[k])]; o.append(']'+end)
        elif k=='fields':
            o.append('"fields": {'); f=list(doc[k].items()); o+=[f' {c(a)}: {c(b)}'+(',' if y<len(f)-1 else '') for y,(a,b) in enumerate(f)]; o.append('}'+end)
        else: o.append(f'"{k}": {c(doc[k])}{end}')
    return '\n'.join(o+['}'])+'\n'
txt=dump(doc); assert json.loads(txt)==doc
Path('tools.json').write_text(txt)
if '--write' in sys.argv: (R/'docs/tools.json').write_text(txt)
print(len(txt.splitlines()),'lines',{t['tool']:len(t['slots']) for t in tools},sum(len(t['slots']) for t in tools))

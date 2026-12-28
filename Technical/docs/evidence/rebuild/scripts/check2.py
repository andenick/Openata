# Checks tools.json against the code of today and against the plan's documents. Run from the repository root:
#   python3 -B Technical/docs/evidence/rebuild/scripts/check2.py            counts and faults; ends with exit code 1 if there is a fault
#   python3 -B Technical/docs/evidence/rebuild/scripts/check2.py --test     plants faults in a copy and checks that each one is found
# Rules changed on 28 December 2026 with the design round (1 to 6) and with its second round of critics (7 to 16), see DESIGN_ROUND.md:
#  1 old plugins under "absorbed" count as placed; their controls live in the window only
#  2 the one tool with 64 host controls is Step Synth (Groovebox before)
#  3 page 1 of every mode: at least 6 of 8 knobs live, at most 2 of them with another meaning (field other_meaning)
#  4 instruments: slots 17 to 24 are the same eight Touch controls; four chord controls where the tool plays chords
#  5 every mode that is not the first of its tool has a Rack; a Rack that only repeats a tool name is a fault; start presets must exist
#  6 chain Racks name tools and modes that exist; Lite folders are not merged, so folder names must be unique; start_here names 16 tools
#  7 a fault gives exit code 1; everything that was only printed before (missing kit entries, doubled preset ids and names, long macro names) is a fault now
#  8 the old controls are read from the source at every run (parse.py), not from the snapshot params.json; a difference between the two is printed
#  9 kind and steps of every slot are compared with the source: whole numbers and switches are lists
# 10 identifiers, host names, engine names and Rack names are unique; Drum Racks name a tool, mode or device that exists
# 11 every Rack has 8 macros, each leads to a control of that tool, in chains and new tools too; Rack macros have at most 16 letters
# 12 modes named in planned, reversed, other_meaning exist; by_pad leads to controls that exist
# 13 latency: the measured start value lies inside the range; mode_automation is false exactly where the modes differ by more than 96 samples
# 14 sidechain is true exactly where the source says so
# 15 no word of a product or maker in names or search words
# 16 the documents agree: tables of REBUILD.md, page 1 and number of controls in the briefs, words of the Touch menus in PUSH_GESTURES.md
import json,re,collections,sys,csv,copy,glob
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent)); import parse
R=Path('Technical'); C=collections.Counter; Q=r'"((?:[^"\\]|\\.)*)"'
TOUCH='press_to press slide_to slide side_to side curve fingers'.split(); CHORD='chord voicing chord_spread strum'.split()
NOCHORD={'bass-synth','lead-synth','fm-bass-drums','drum-kit','kick','hand-drums','step-synth'}
MAKERS='808 909 303 606 707 rhodes wurlitzer wurli hammond leslie moog minimoog mellotron juno jupiter prophet dx7 dx ott serum massive kontakt clavinet clav hohner fairlight mpc sp-1200 la-2a 1176 ssl neve pultec marshall fender vox simpler auto-tune autotune melodyne harmonizer eventide roland korg yamaha solina cs-80 oberheim omnisphere zimmer vangelis reese hoover linn linndrum walkman spotify youtube soundtoys valhalla lexicon nintendo commodore ableton push buchla waldorf nord virus sylenth trackspacer izotope komplete'.split()

# ---- the code of today
CORE={p.name:p.read_text() for p in [*(R/'crates/ct-core/src').glob('*.rs'),*(R/'crates/ct-dsp/src').rglob('*.rs')]}
def texts(s): return [p.read_text() for p in sorted((R/'plugins'/s/'src').rglob('*.rs'),key=lambda p:p.name!='lib.rs')]
def number(x,src):
    x=re.sub(r' as \w+','',x.strip())
    if re.fullmatch(r'-?\d+',x): return int(x)
    return next(int(m[1]) for t in src for m in [re.search(r'const '+re.escape(x.split('::')[-1])+r': \w+ = (-?\d+)',t)] if m)
def words(s,kind,arg,src):
    """The entries of a list; only their number, as blanks, where the source builds the list by a loop."""
    if arg.startswith('&['): return re.findall(Q,arg)
    p=arg.strip('& ').split('::'); own=[(R/'plugins'/s/'src'/(p[-2]+'.rs'))] if len(p)>1 else []
    for t in [CORE['sync.rs']] if kind=='sync' else [f.read_text() for f in own if f.exists()]+src+list(CORE.values()):
        m=re.search(r'(?:const|static) '+p[-1]+r': [^=]*=\s*&?\[(.*?)\];',t,re.S)
        if m: return re.findall(Q,m[1])
        m=re.search(r"(?:const|static) "+p[-1]+r": \[&(?:'static )?str; (\d+)\]",t)
        if m: return ['']*int(m[1])
    raise SystemExit(f'{s}: list {arg} not found')
def shape_of(s,body,src,deep=0):
    """None for a smooth control, else its entries."""
    k=re.match(r'\s*(?:(?:ParamSpec|P)::)?(\w+)',body)[1]; a=[x.strip() for x in parse.split_top(body[body.index('(')+1:],',')]
    if k in('lin','log','skew','pct','bipolar','db','hz','ms'): return None
    if k=='toggle': return ['off','on']
    if k=='int': return ['']*(number(a[3],src)-number(a[2],src)+1)
    if k in('choice','sync'): return words(s,k,'NAMES' if k=='sync' else a[2],src)
    for t in src: # a small function of the plugin that makes several equal controls
        m=re.search(r'fn '+k+r'\([^{]*\{\s*(P::.*)',t,re.S)
        if m and deep<3: return shape_of(s,m[1],src,deep+1)
    raise SystemExit(f'{s}: constructor {k} not found')
class Now: pass
now=Now(); now.slugs={p.name for p in (R/'plugins').iterdir() if p.is_dir()}; now.max={p.name for p in (R/'m4l/devices').iterdir() if p.is_dir()}
now.p={}; now.side={}; now.presets={}
for s in sorted(now.slugs):
    src=texts(s); now.p[s]=[dict(id=x['id'],name=x['name'],kind=x['kind'],list=shape_of(s,x['body'],src)) for x in parse.params(s)]
    now.side[s]='sidechain: true' in src[0]
    now.presets[s]=[x['name'] for x in json.loads((R/'plugins'/s/'presets.json').read_text())['presets']],re.findall(r'Preset \{\s*name: "([^"]+)"',''.join(src))
now.latency={r['slug']:int(r['latency_samples']) for r in csv.DictReader(open('Outputs/performance/load.csv'))}
now.kits=json.loads((R/'crates/ct-kits/kits.json').read_text())['kits']
now.docs={n:(R/'docs'/n).read_text() for n in('REBUILD.md','PUSH_GESTURES.md','FINDING_SOUNDS.md','DESIGN_ROUND.md','briefs/film_instrument.md','briefs/fm_synth.md','briefs/fm_bass_drums.md','briefs/multi_effect.md','briefs/synth_chords.md')}

def target(q,m): # what a slot leads to in a mode; None if idle, '+' if planned
    x=q['to'].get(m) if 'to' in q else q['id']
    return x or ('+' if m in q.get('planned',[]) else None)

def check(d,say=print,docs=now.docs):
    T=d['tools']; by={t['tool']:t for t in T}; bad=[]; F=lambda *x: bad.append(' | '.join(map(str,x))); twice=lambda l:[k for k,v in C(l).items() if v>1]
    AB=[a for t in T for a in t.get('absorbed',[])]; M=[(t,m) for t in T for m in t['modes']]
    # ---- every folder once
    for got,want,what in(([m['from'] for _,m in M if m['from']]+[a['from'] for a in AB],now.slugs,'plugins'),([x['from'] for x in d['devices']],now.max,'Max devices')):
        ok=set(got)==want and not twice(got); say(f'{what}: {len(want)} folders, {len(got)} sources, {"each exactly once" if ok else "WRONG"}')
        if not ok: F(what,set(got)^want,twice(got))
    if len(d['start_here'])!=16 or twice(d['start_here']) or not set(d['start_here'])<=set(by): F('start_here',d['start_here'])
    for what,l in(('tool',[t['tool'] for t in T]),('name',[t['name'] for t in T]),('id',[t['id'] for t in T]),('host_name',[t['host_name'] for t in T]+[x['host_name'] for x in d['devices'] if not x['merge_into']]),('engine',[e for t in T for e in {m['engine'] for m in t['modes']+t.get('absorbed',[])}]),('Rack',[x['name'] for k in('racks','chain_racks','drum_racks') for x in d[k]]),('Max folder',[x['folder'] for x in d['devices'] if not x['merge_into']])):
        if twice(l): F(what,'used twice',twice(l))
    for t in T:
        if t['id']!='org.openata.'+t['tool'] or t['host_name']!='Openata '+t['name']: F(t['tool'],'id or host name does not follow the rule')
    n={t['tool']:len(t['slots']) for t in T}; planned=sum(bool(q.get('planned')) for t in T for q in t['slots'])
    say('tools',len(T),dict(C(t['kind'] for t in T)),dict(C(t['shape'] for t in T)),'| modes of old plugins',sum(t['shape']=='modes' for t,_ in M),'| with a Mode control',sum(any(q['id']=='mode' for q in t['slots']) for t in T))
    say('host controls',sum(n.values()),'planned',planned,'| free places',{k:63-v for k,v in n.items() if v>50})
    # ---- slots
    kinds=C(); P={s:{p['id']:p for p in v} for s,v in now.p.items()}; placed=sum(len(a['window_only']) for a in AB); per={}
    for t in T:
        S=t['slots']; ids=[q['id'] for q in S]; names=[q['name'] for q in S]; modes={m['mode'] for m in t['modes']}
        if twice(ids) or twice(x.lower() for x in names) or [x for x in names if len(x)>16]: F(t['tool'],'control ids or names',twice(ids),twice(x.lower() for x in names),[x for x in names if len(x)>16])
        if len(S)>(64 if t['tool']=='step-synth' else 63): F(t['tool'],'too many controls',len(S))
        if 'mode' in ids and ids[8]!='mode': F(t['tool'],'Mode is not knob 9')
        if t['kind']=='instrument':
            if t['tool']!='step-synth' and ids[16:24]!=TOUCH: F(t['tool'],'page Touch',ids[16:24])
            if (set(CHORD)<=set(ids))!=(t['tool'] not in NOCHORD): F(t['tool'],'chord controls')
        for q in S:
            if q['kind'] not in('smooth','list','lists','mixed'): F(t['tool'],q['name'],'kind',q['kind'])
            if not set(q.get('planned',[]))|set(q.get('reversed',[]))|set(q.get('to',{}))<=modes: F(t['tool'],q['name'],'unknown mode in to, planned or reversed')
            b=q.get('by_pad')
            if b and b!='window' and [x for x in 'kick rim snare clap tom closed open cymbal'.split() if b.replace('<drum>',x) not in ids]: F(t['tool'],q['name'],'by_pad',b)
            if t['shape'] in('modes','single'): # kind and steps against the source
                L=[P[m['from']][q['to'][m['mode']]]['list'] for m in t['modes'] if q['to'].get(m['mode'],'(mode)')!='(mode)' and q['to'][m['mode']] in P[m['from']]]
                if L:
                    z=[len(x) for x in L if x is not None]; k='smooth' if not z else 'mixed' if len(z)<len(L) else 'list' if len(set(z))==1 else 'lists'; st=z[0] if k=='list' else z if k=='lists' else None
                    if (k,st)!=(q['kind'],q.get('steps')): F(t['tool'],q['name'],'kind',q['kind'],q.get('steps'),'but the source has',k,st)
                if len(q['to'])>1 and q['id']!='mode': kinds[q['kind']]+=1
            elif not q.get('range'): F(t['tool'],q['name'],'no range')
        for m in t['modes']:
            s=m['from']; w=m.get('window_only',[])
            if not s: continue
            own=P[s]; placed+=len(own)
            if t['shape']=='chain':
                g={z[2] or q['id'] for q in S for part in q['was'].split(';') for z in [re.match(r'\s*(\w+)(?: (\w+))? \d+/\d+',part)] if z and z[1]==s}
                if (g|set(w))&set(own)!=set(own): F(t['tool'],s,'controls without a place',set(own)-g-set(w))
                continue
            got=[q['to'][m['mode']] for q in S if q['to'].get(m['mode'],'(mode)')!='(mode)']
            if C(got+w)!=C(list(own)): F(t['tool'],s,'controls',C(got+w)-C(list(own)),C(list(own))-C(got+w))
            name={q['to'].get(m['mode']):q['name'] for q in S}
            for k,q in enumerate(S):
                x=target(q,m['mode']); same=[i for i,p in own.items() if p['name'].lower()==q['name'].lower() and i!=x and not(name.get(i,'')!=p['name'] and name.get(i,'').lower().endswith(p['name'].lower()))]
                if same and x not in('+','(mode)'): F(t['tool'],m['mode'],'knob',k+1,q['name'],'has a name that belongs to',same)
            live=[k for k,q in enumerate(S) if target(q,m['mode'])]; pages=[sum(k//8==p for k in live) for p in range(max(live)//8+1)]; per[t['tool']+'/'+m['mode']]=pages
            if 0 in pages: F(t['tool'],m['mode'],'empty page',pages)
            oth=m.get('other_meaning',[])
            if pages[0]<6 or len(oth)>2 or not set(oth)<={S[k]['id'] for k in live if k<8}: F(t['tool'],m['mode'],'page 1',pages[0],oth)
            for q in S[:8]:
                p=own.get(q['to'].get(m['mode']))
                if p and q['name'].lower()!=p['name'].lower() and (p['kind']=='toggle' or re.search('ceiling|threshold|guard|gate|freeze|stop|hold',p['name'].lower())): F(t['tool'],m['mode'],q['name'],'hides the switch, ceiling or threshold',p['name'])
        # ---- latency, sidechain
        for m in t['modes']:
            if not m['from']: continue
            at=now.latency.get(m['from'],0); a,b=m.get('latency',[at,at])
            if not a<=at<=b or not 'latency' in m and at>32: F(t['tool'],m['mode'],'latency',m.get('latency'),'measured at the start',at)
            if bool(m.get('sidechain'))!=now.side[m['from']]: F(t['tool'],m['mode'],'sidechain',m.get('sidechain'),'source',now.side[m['from']])
        if t['shape']=='modes':
            l=[x for m in t['modes'] for x in m.get('latency',[now.latency.get(m['from'],0)])]
            if t.get('mode_automation')!=(max(l)-min(l)<=96): F(t['tool'],'mode_automation',t.get('mode_automation'),'latency from',min(l),'to',max(l))
    for a in AB:
        if C(a['window_only'])!=C(list(P[a['from']])): F(a['from'],'absorbed controls')
    say('old controls with a place',placed,'of',sum(map(len,P.values())),'| slots shared by modes',sum(kinds.values()),dict(kinds))
    say('window only',sum(len(m.get('window_only',[])) for t,m in M if t['shape']!='chain'),'+ chains',{m['from']:len(m['window_only']) for t,m in M if t['shape']=='chain' and 'window_only' in m},'+ absorbed',{a['from']:len(a['window_only']) for a in AB})
    cells=[(q,m['mode']) for t,m in M if t['shape']=='modes' for q in t['slots'][:8]]; idle=sum(target(q,m) is None for q,m in cells); say('page 1 in tools with modes:',len(cells),'places,',idle,'idle')
    say('live knobs per page:',{k:v for k,v in per.items() if by[k.split('/')[0]]['shape']=='modes'})
    # ---- presets and kits
    ids=[(t['tool'],m.get('mode',m['engine']),x) for t in T for m in t['modes']+t.get('absorbed',[]) if m['from'] for l in now.presets[m['from']] for x in l]; of={m['from']:t['tool'] for t in T for m in t['modes']+t.get('absorbed',[]) if m['from']}
    chain={t['tool']:sum(i[0]==t['tool'] for i in ids) for t in T if t['shape']=='chain'}
    say('presets',sum(len(a) for a,_ in now.presets.values()),'+',sum(len(b) for _,b in now.presets.values()),'| converted',chain,'| names twice in a tool',twice((a,x) for a,_,x in ids))
    if twice(ids): F('preset ids twice',twice(ids))
    have={(a,x) for a,_,x in ids}; refs=[q for k in now.kits for tr in k['tracks'] for q in tr['chain']]; miss=[q for q in refs if (of.get(q.split(': ')[0]),q.split(': ',1)[1]) not in have]
    say('kits',len(now.kits),'tracks',sum(len(k['tracks']) for k in now.kits),'entries',len(refs))
    if miss: F('kit entries not found',miss)
    # ---- Racks
    r=d['racks']; have={(x['tool'],x.get('mode')) for x in r}; need={(t['tool'],m['mode']) for t in T if t['shape']=='modes' or t['tool']=='sampler' for m in t['modes'][1:]}; tn={t['name'].lower() for t in T}
    say('racks',len(r),'modes that are not the first',len(need),'| chain racks',len(d['chain_racks']),'| drum racks',len(d['drum_racks']))
    if need-have: F('modes without a Rack',need-have)
    rep=[x['name'] for x in r+d['chain_racks'] if x['name'].replace(' (Openata)','').lower() in tn]
    if rep: F('Racks that only repeat a tool name',rep)
    for x in r:
        t=by.get(x['tool'])
        if not t or x.get('mode') and x['mode'] not in[m['mode'] for m in t['modes']]: F(x['name'],'tool or mode'); continue
        m=x.get('mode') or t['modes'][0]['mode']; reach={target(q,m) for q in t['slots'] if t['shape']!='chain'}|({q['id'] for q in t['slots']} if t['shape'] in('chain','new') else set())
        if len(x['macros'])!=8 or [k for k in x['macros'] if len(k)>16] or not set(x['macros'].values())<=reach: F(x['name'],'macros',[k for k in x['macros'] if len(k)>16],set(x['macros'].values())-reach,len(x['macros']))
        if 'start_from' in x and not any(i[0]==t['tool'] and i[2]==x['start_from'] and (t['shape']=='chain' or i[1]==m) for i in ids): F(x['name'],'start preset',x['start_from'])
    for x in d['chain_racks']:
        for y in x['tools']:
            a,_,b=y.partition('/'); t=by.get(a)
            if not t or b and b not in[m['mode'] for m in t['modes']] or t['shape']=='modes' and not b: F(x['name'],y)
        if 'macros' in x: F(x['name'],'chain Racks have the common eight macros, no list of their own')
    lite={x['folder'] for x in d['devices'] if not x['merge_into']}
    for x in d['drum_racks']:
        t=by.get(x.get('tool'))
        if x.get('device') not in lite and not(t and t['kind']=='instrument' and (not x.get('mode') or x['mode'] in[m['mode'] for m in t['modes']])): F(x['name'],'tool, mode or device')
    for x in d['devices']:
        if x['tool'] and x['tool'] not in by: F(x['name'],'tool')
    say('Max devices after',len(lite),'Lite',sum(x.endswith('-lite') for x in lite))
    # ---- words of makers
    for w in [t['name'] for t in T]+[s for t in T for s in t['search']]+[x['name'] for x in r+d['chain_racks']]+[x['name'] for x in d['devices']]:
        if set(re.findall(r'[a-z0-9-]+',w.lower()))&set(MAKERS): F('word of a maker or product',w)
    # ---- the documents
    if docs:
        rows={}
        for line in docs['REBUILD.md'].split('### Effects')[0].split('### Instruments')[-1].splitlines()+docs['REBUILD.md'].split('### Effects')[-1].split('**Page order')[0].splitlines():
            c=[x.strip() for x in line.strip('| ').split(' | ')]
            if len(c)==5: rows[c[0]]=c
        for t in T:
            c=rows.get(t['name']); p1=', '.join(q['name'] for q in t['slots'][:8])
            if not c: F('REBUILD.md','no row for',t['name']); continue
            if c[2]!=str(n[t['tool']]): F('REBUILD.md',t['name'],'controls',c[2],'but',n[t['tool']])
            if c[3]!=p1: F('REBUILD.md',t['name'],'page 1',c[3],'but',p1)
            miss=[m['from'] for m in t['modes']+t.get('absorbed',[]) if m['from'] and not re.search(r'\b'+m['from']+r'\b',c[1])]
            if miss: F('REBUILD.md',t['name'],'fed by',miss)
        for s in(f'{len(T)} tools',f'{sum(n.values()):,} host controls, {planned} of them planned',f'{len(r)} Racks',f'{idle} are idle',f'{sum(kinds.values())} slots that serve several modes, {kinds["smooth"]} are smooth and {kinds["list"]} are lists; {kinds["lists"]+kinds["mixed"]} mix'):
            if s not in docs['REBUILD.md']: F('REBUILD.md','does not say',s)
        for s in(f'| Host controls | 1,121 | {sum(n.values()):,}, of them {planned} planned |',f'**{len(r)}**, and 16 chains',f'{idle} of {len(cells)}'):
            if s not in docs['DESIGN_ROUND.md']: F('DESIGN_ROUND.md','does not say',s)
        for f,t in(('briefs/film_instrument.md','layer-synth'),('briefs/fm_synth.md','fm-synth'),('briefs/fm_bass_drums.md','fm-bass-drums'),('briefs/multi_effect.md','multi-fx')):
            p1='**'+', '.join(q['name'] for q in by[t]['slots'][:8])+'**'
            if p1 not in docs[f] or f'Controls: {n[t]} in' not in docs[f]: F(f,'page 1 or number of controls; expected',p1,n[t])
            page2=re.sub(r'\*','',next((l for l in docs[f].splitlines() if re.match(r'\| 2\b',l)),'')).split('|')[2:3]; want=', '.join(q['name'] for q in by[t]['slots'][8:16])
            if not page2 or page2[0].strip()!=want: F(f,'page 2',page2,'but',want)
        g=docs['PUSH_GESTURES.md'].split('## 3.')[-1].split('## 4.')[0]; seen=set()
        for line in g.splitlines():
            c=[x.strip() for x in line.strip('| ').split(' | ')]
            if len(c)<2: continue
            label=re.sub(r'\*\*|\(new\)','',c[0]).strip(); seen|={x.strip() for x in label.split(',')}
            t=next((t for t in T if label==t['name'] or label.startswith(t['name']+', ')),None)
            if not t or t['shape'] not in('modes','single') or t['kind']!='instrument': continue
            m=next((m for m in t['modes'] if label.endswith(', '+m['name'])),t['modes'][0])
            for menu,cell in(('press_to',c[1]),('slide_to',c[2])):
                today=[x.lower() for x in P[m['from']][menu]['list']]
                for w in re.split(r', (?![^(]*\))',cell):
                    b=w.strip(); start=b.startswith('**'); b=b[2:-2] if start and b.endswith('**') else b.replace('**',''); new=b.startswith('*'); old=re.search(r'\(today "([^"]+)"\)',b); word=(old[1] if old else b.strip('* ')).lower()
                    if (word in today)==new: F('PUSH_GESTURES.md',label,menu,b,'is marked as '+('new but exists' if new else 'there but the source has '+', '.join(today)))
        for t in T:
            if t['name'] not in seen: F('PUSH_GESTURES.md','no row for',t['name'])
        want=', '.join(by[x]['name'] for x in d['start_here'])
        if want not in docs['FINDING_SOUNDS.md']: F('FINDING_SOUNDS.md','the sixteen; expected',want)
    return bad

def planted(d):
    """Each entry breaks one thing. A script that finds nothing here is worth nothing."""
    tool=lambda x,n:next(t for t in x['tools'] if t['tool']==n); slot=lambda x,n,i:next(q for q in tool(x,n)['slots'] if q['id']==i); rack=lambda x,n:next(r for r in x['racks'] if r['name'].startswith(n))
    def swap(l,a,b): l[a],l[b]=l[b],l[a]
    def macro(r,old,new): r['macros'][new]=r['macros'].pop(old)
    return {
    'a plugin is missing':lambda x:tool(x,'delay')['modes'][0].update({'from':'stillness'}),'a control has no slot':lambda x:tool(x,'kick')['slots'].pop(3),'a control stands twice':lambda x:slot(x,'kick','tune')['to'].update(main='drive'),
    'a chain loses a control':lambda x:slot(x,'eq','low_freq').update(was=''),'a Max device is missing':lambda x:x['devices'].pop(),'two tools with one id':lambda x:tool(x,'synth').update(id=tool(x,'eq')['id']),
    'a new control list has no range':lambda x:slot(x,'multi-fx','push').pop('range'),'whole number marked smooth':lambda x:(slot(x,'strings','players').update(kind='smooth'),slot(x,'strings','players').pop('steps')),'wrong number of steps':lambda x:slot(x,'organ','rotor').update(steps=4),
    'false latency':lambda x:tool(x,'ducker')['modes'][1].update(latency=[0,0]),'Mode automatable across a delay':lambda x:tool(x,'compressor').update(mode_automation=True),'sidechain forgotten':lambda x:tool(x,'filter')['modes'][0].pop('sidechain'),
    'planned in an unknown mode':lambda x:slot(x,'synth','chord').update(planned=['no-such-mode']),'reversed in an unknown mode':lambda x:slot(x,'reverb','tone').update(reversed=['no-such-mode']),
    'Rack macro leads nowhere (chain)':lambda x:rack(x,'Equalizer')['macros'].update({'Low cut':'no_such'}),'Rack macro leads nowhere (new tool)':lambda x:rack(x,'Sample Slicer')['macros'].update(Start='no_such'),'Rack macro name too long':lambda x:macro(rack(x,'Harp'),'Pick','A name far beyond sixteen letters'),
    'Rack opens with an unknown preset':lambda x:rack(x,'Choir').update(start_from='No such preset'),'Rack repeats a tool name':lambda x:rack(x,'Choir').update(name='Reverb (Openata)'),'Drum Rack with an unknown tool':lambda x:x['drum_racks'][0].update(tool='no-such-tool'),
    'chain Rack with a tool but no mode':lambda x:x['chain_racks'][1]['tools'].append('reverb'),'product as a search word':lambda x:tool(x,'drum-kit')['search'].append('808'),'page Touch in another order':lambda x:swap(tool(x,'organ')['slots'],16,17),
    'Mode is not knob 9':lambda x:swap(tool(x,'synth')['slots'],8,9),'control name too long':lambda x:slot(x,'organ','drive').update(name='Drive of the whole amplifier'),'page 1 differs from REBUILD.md':lambda x:swap(tool(x,'kick')['slots'],0,1),
    'page 1 differs from its brief':lambda x:swap(tool(x,'layer-synth')['slots'],6,7),'two tools exchange their plugin':lambda x:(tool(x,'delay').update(modes=tool(x,'freeze')['modes']),tool(x,'freeze').update(modes=json.loads(json.dumps([m for t in d['tools'] if t['tool']=='delay' for m in t['modes']])))),
    'a kit loses its sound':lambda x:tool(x,'guitar-fx')['modes'][0].update({'from':None}),'by_pad leads nowhere':lambda x:slot(x,'drum-kit','tune').update(by_pad='<drum>_pitch'),'Lite folder used twice':lambda x:x['devices'][1].update(folder=x['devices'][0]['folder']),
    'other_meaning on an idle knob':lambda x:tool(x,'chorus-phaser')['modes'][1].update(other_meaning=['no_such']),'start_here with 15':lambda x:x['start_here'].pop()}

if __name__=='__main__':
    file=[a for a in sys.argv[1:] if not a.startswith('--')]; d=json.load(open(file[0] if file else R/'docs/tools.json'))
    if '--test' in sys.argv:
        quiet=lambda *a:None; base=check(d,quiet); missed=[]
        for name,f in planted(d).items():
            x=copy.deepcopy(d); f(x); found=[b for b in check(x,quiet) if b not in base]; missed+=[] if found else [name]; print('found ' if found else 'MISSED',name,'|',found[0][:110] if found else '')
        # and one in a document
        x={**now.docs,'PUSH_GESTURES.md':now.docs['PUSH_GESTURES.md'].replace('**Lip**','**Lap**')}; ok=len(check(d,quiet,x))>len(base); missed+=[] if ok else ['word in PUSH_GESTURES.md']; print('found ' if ok else 'MISSED','a Touch word that the source does not have')
        print(len(planted(d))+1,'planted,',len(missed),'missed'); sys.exit(bool(missed or base))
    snap=json.load(open(R/'docs/evidence/rebuild/params.json')); snap={s:[p['id'] for p in (v['params'] if isinstance(v,dict) else v)] for s,v in snap.items()}
    print('controls that differ from the snapshot params.json:',{s:sorted(set(snap.get(s,[]))^{p['id'] for p in v}) for s,v in now.p.items() if set(snap.get(s,[]))!={p['id'] for p in v}} or 'none')
    bad=check(d); print('ALL OK' if not bad else f'FAIL, {len(bad)} faults',*bad,sep='\n  '); sys.exit(bool(bad))

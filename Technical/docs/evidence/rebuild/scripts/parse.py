import re,os,glob,json
R='Technical/plugins/'
def split_top(s,sep):
    out=[];d=0;cur='';i=0;instr=False
    while i<len(s):
        c=s[i]
        if instr:
            cur+=c
            if c=='\\': cur+=s[i+1]; i+=1
            elif c=='"': instr=False
        elif c=='"': instr=True;cur+=c
        elif s[i:i+2]=='//':
            j=s.find('\n',i); i=j if j>=0 else len(s); continue
        elif c in '([{': d+=1;cur+=c
        elif c in ')]}': d-=1;cur+=c
        elif c==sep and d==0: out.append(cur);cur=''
        else: cur+=c
        i+=1
    if cur.strip(): out.append(cur)
    return out
def block(s,start):
    d=0;instr=False;i=start
    while True:
        c=s[i]
        if instr:
            if c=='\\': i+=1
            elif c=='"': instr=False
        elif c=='"': instr=True
        elif s[i:i+2]=='//':
            i=s.find('\n',i)
        elif c=='{': d+=1
        elif c=='}':
            d-=1
            if d==0: return s[start+1:i]
        i+=1
def params(slug):
    res=[]
    for f in sorted(glob.glob(R+slug+'/src/**/*.rs',recursive=True)):
        s=open(f).read()
        for m in re.finditer(r'params!\s*\{',s):
            b=block(s,m.end()-1)
            for e in split_top(b,';'):
                if not e.strip(): continue
                mm=re.match(r'\s*(?:#\[.*?\]\s*)*(\w+)\s*=\s*(.*)$',e,re.S)
                if not mm: print('??',slug,e[:80]); continue
                body=mm.group(2)
                idm=re.search(r'\(\s*"([^"]+)"\s*,\s*"([^"]+)"',body)
                kind=re.match(r'\s*(?:P::)?(\w+)',body).group(1)
                res.append(dict(const=mm.group(1),id=idm.group(1) if idm else None,name=idm.group(2) if idm else None,kind=kind,body=' '.join(body.split()),file=f.replace(R,'')))
    return res
if __name__=='__main__':
    P={s:params(s) for s in sorted(os.listdir(R)) if os.path.isdir(R+s)}
    json.dump(P,open('params.json','w'),indent=1)
    print(sum(len(v) for v in P.values()),len(P))
    print({k:len(v) for k,v in P.items()})
    for k,v in P.items():
        for x in v:
            if x['id'] is None: print('no id',k,x['const'],x['body'][:100])
        ids=[x['id'] for x in v]
        if len(ids)!=len(set(ids)): print('dup',k)

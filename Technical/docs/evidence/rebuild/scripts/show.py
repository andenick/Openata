import json,sys
d=json.load(open('tools.json'))
for t in d['tools']:
    if sys.argv[1:] and t['tool'] not in sys.argv[1:]: continue
    ms=[m['mode'] for m in t['modes']]; print('##',t['tool'],len(t['slots']),ms)
    for p in range(0,len(t['slots']),8):
        print(f' p{p//8+1}: '+' ; '.join(q['name']+(('('+'/'.join(q['to'].get(m,'+' if m in q.get('planned',[]) else '-') for m in ms)+')') if len(ms)>1 and 'to' in q and q['id']!='mode' else '')+{'mixed':'!','lists':'?'}.get(q['kind'],'') for q in t['slots'][p:p+8]))

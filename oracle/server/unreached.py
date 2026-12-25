"""What no scene has reached, and why. Reads target/cover/all.lcov and target/explore/*.lcov.

unreached.py [n]                  totals by reason and the n files with the most open lines (writes target/open.json, 90 s)
unreached.py show <min> <files>   the open pieces of these files, with the conditions that lead there

"Open" means that no reason was found, not that a player can get there."""
import collections, glob, json, os, pathlib, re, sys
os.chdir(pathlib.Path(__file__).resolve().parents[2])


def show():
    O=json.load(open('target/open.json')); mn=int(sys.argv[2])
    def short(c):
        c=re.sub(r'player\.get_quest_stage\((?:ServerConstantsQuests::)?([\w.()]+?)\)',r'STAGE(\1)',c); c=c.replace('player.get_carried_items().','CI.').replace('.has_catalog_id_2','.has').replace(', &Optional::of(&Some(false))','').replace('get_equipment().has_equipped','WEARS').replace('player.get_cache().','CACHE.').replace('.id()','').replace('Functions::','').replace('ItemId::','').replace('NpcId::','').replace('get_inventory().','INV.')
        return c[:150]
    for w in sys.argv[3:]:
      for f in [f for f in O if f.endswith('/port/'+w+'.rs') or f.endswith('/'+w+'.rs')]:
        src=open(f).read().split('\n'); L=sorted(O[f]); print('=====',f.split('/port/')[1],len(L)); i=0; last=[]
        while i<len(L):
            j=i
            while j+1<len(L) and L[j+1]-L[j]<=2: j+=1
            a,b=L[i],L[j]; n=j-i+1; i=j+1
            if n<mn: continue
            ind=99; ch=[]; k=a+1
            while k>1:
                k-=1; x=src[k-1]
                if not x.strip() or x.strip()=='}': continue
                d=len(x)-len(x.lstrip())
                if d<ind:
                    if k!=a: ch.append(f'{k}:{short(x.strip())}')
                    ind=d
                    if '} else' in x and k!=a:
                        ind=d+1 # show the first condition as well
                        for q in range(k-1,0,-1):
                            y=src[q-1]; e=len(y)-len(y.lstrip())
                            if e==d and y.strip() and not y.strip().startswith('}'): ch.append(f'   not {q}:{short(y.strip())}'); break
                            if e<d: break
                        ind=d
                    if re.match(r'\s*(pub(\(\w+\))? )?(async )?fn ',x): break
            ch=[c for c in ch[::-1] if 'Box::pin' not in c]
            if re.search(r'fn (new\w*|init\w*|is_members)\(',ch[0] if ch else src[a-1]): continue
            ch=[re.sub(r'(\d+):.*?fn (\w+).*',r'\1:fn \2',c) for c in ch]
            same=0
            while same<len(ch) and same<len(last) and ch[same]==last[same]: same+=1
            print(f'* {a}-{b} ({n})', '^'*same+' '.join(['']+[('\n      '+c) for c in ch[same:]])); last=ch
            for q in range(a,min(b,a+int(os.environ.get("P","1"))-1)+1): print('            >',short(src[q-1].strip())[:110])


if sys.argv[1:2] == ["show"]:
    show(); sys.exit()

H=collections.defaultdict(dict)
for l in ['target/cover/all.lcov']+glob.glob('target/explore/*.lcov'):
    cur=None
    for x in open(l):
        if x.startswith('SF:'):
            f=x.strip().replace('\\','/').split('/crates/')[-1]; cur=H['crates/'+f] if '/src/port/' in f else None
        elif cur is not None and x.startswith('DA:'):
            n,c=x[3:].split(',')[:2]; cur[int(n)]=cur.get(int(n),0)+int(c)
conf={}
for x in open('cache/openrsc/rustclient.conf'):
    m=re.match(r'\s*(\w+):\s*(true|false)\b',x)
    if m: conf[m[1].lower()]=m[2]=='true'
ids=dict((m[1],int(m[2])) for m in re.finditer(r'(\w+)\((-?\d+)',open(glob.glob('reference/openrsc/server/src/com/openrsc/server/constants/ItemId.java')[0]).read()))
npcs=dict((m[1],int(m[2])) for m in re.finditer(r'(\w+)\((-?\d+)',open(glob.glob('reference/openrsc/server/src/com/openrsc/server/constants/NpcId.java')[0]).read()))
STAFF=r'is_mod\(|is_admin\(|is_dev\(|is_super_mod\(|is_event\(|is_staff|has_elevated_priveledges|is_player_mod|in_mod_room|is_owner|is_invisible|is_invulnerable'
CUST=r'is_retro_client|retro_client|using_custom_client|is_using_\w*custom|\.get_noted\(\)|get_party|get_clan|custom_client|is_ironman|is_iron_man|get_iron_man|cert_opt_out|bank_pin_opt_out|EnchantedCrowns::should|holiday|Morph|morph'
def low(c): return c.replace('_','').lower()
off={low(k) for k,v in conf.items() if not v}; on={low(k) for k,v in conf.items() if v}
def why(cond):
    """a reason for the condition never being true"""
    m=re.findall(r'(!?)(?:[\w().&]|::)*?(?:\bf\(\)|config\(\))\.(\w+)(?:\.get\(\))?',cond)
    for neg,k in m:
        k=low(k)
        if '||' not in cond and ((k in off and not neg) or (k in on and neg)): return 'setting '+k
    if re.search(CUST,cond) and '||' not in cond and not re.search(r'!\w[\w.()]*('+CUST+')',cond): return 'custom client or item'
    if re.search(STAFF,cond) and not re.search(r'!\w[\w.()]*('+STAFF+')',cond) : return 'staff'
    it=re.findall(r'ItemId::(\w+)',cond)
    if it and all(ids.get(i,0)>1289 for i in it) and '!=' not in cond and not re.search(r'!\w',cond): return 'custom item'
    n=re.findall(r'NpcId::(\w+)',cond)
    if n and all(npcs.get(i,0)>793 for i in n) and '!=' not in cond: return 'custom npc'
F=[] # functions: file,name,impl,start,end
SRC={}
for f in H:
    src=SRC[f]=open(f).read().split('\n'); impl='';
    for i,x in enumerate(src,1):
        if m:=re.match(r'impl(?:<.*?>)? (?:\w+ for )?(\w+)',x): impl=m[1]
        if m:=re.match(r'(\s*)(?:pub(?:\([a-z]+\))? )?(?:async )?fn (\w+)',x):
            e=next((j for j in range(i,len(src)+1) if src[j-1].startswith(m[1]+'}')),i); F.append((f,m[2],impl,i,e))
inside=collections.defaultdict(dict)
for k,(f,n,im,a,b) in enumerate(F):
    for l in range(a,b+1): inside[f][l]=k
def chain(f,l):
    src=SRC[f]; ind=len(src[l-1])-len(src[l-1].lstrip()); out=[]; i=l
    while i>1:
        i-=1; x=src[i-1]
        if not x.strip(): continue
        d=len(x)-len(x.lstrip())
        if d<ind:
            out.append(x.strip()); ind=d
            if re.match(r'\s*(pub(\(\w+\))? )?(async )?fn ',x): break
    return out
ran=[any(H[f].get(l) for l in range(a,b+1)) for f,n,im,a,b in F]
sites=collections.defaultdict(list) # name -> lines
for f in H:
    for i,x in enumerate(SRC[f],1):
        if re.match(r'\s*(pub(\(\w+\))? )?(async )?fn ',x): continue
        for m in re.finditer(r'(\w+)::(\w+)\(|\.(\w+)\(|(\w+)::(\w+)\b',x):
            n=m[2] or m[3] or m[5]; q=m[1] or m[4]; sites[n].append((f,i,q))
reason={}
arms=collections.defaultdict(list); arm_at=collections.defaultdict(dict); armsites=collections.defaultdict(list)
for f in H:
    if 'rsc-content' not in f: continue
    for i,x in enumerate(SRC[f],1):
        if m:=re.match(r'(\s*)(\w+)::([A-Z0-9_]+) => \{$',x):
            e=next((j for j in range(i,len(SRC[f])+1) if SRC[f][j-1].startswith(m[1]+'}') and len(SRC[f][j-1])-len(SRC[f][j-1].lstrip())==len(m[1])),i); arms[f,m[2],m[3]]=(i,e)
    for i,x in enumerate(SRC[f],1):
        for m in re.finditer(r'(\w+)::([A-Z0-9_]+)\b(?!\.id| =>)',x):
            if (f,m[1],m[2]) in arms and '(' in x: armsites[f,m[1],m[2]].append(i)
arms={k:v for k,v in arms.items() if armsites[k] and not k[1].endswith('Id')}
def in_arm(f,l): return [k for k,(a,b) in arms.items() if k[0]==f and a<=l<=b]
live={k for k,(a,b) in arms.items() if any(H[k[0]].get(l) for l in range(a+1,b+1))}
while 1:
    n=len(live)
    for k in arms:
        if k not in live and any(all(o in live for o in in_arm(k[0],i) if o!=k) and not (arms[k][0]<=i<=arms[k][1]) for i in armsites[k]): live.add(k)
    if len(live)==n: break
dead_arm={(k[0],l) for k,(a,b) in arms.items() if k not in live for l in range(a,b+1)}
def line_reason(f,l):
    if (f,l) in dead_arm: return "no way into this part of the dialogue"
    for c in chain(f,l):
        if re.match(r'(}? ?else )?if |} else if |while ',c) and (r:=why(c)): return r
    k=inside[f].get(l)
    if k is not None and k in reason: return reason[k]
    if re.match(r'} else if |if ',SRC[f][l-1].strip()) and False: return None
TABLE=re.compile(r"\s*[A-Z][A-Z0-9_]*: (for<'b> )?fn\(")
def off_line(f,l):
    if re.search(r'Ok\(_\) => unreachable!|Err\(thrown\) => throw',SRC[f][l-1]): return 'only there for the translation'
    if (f,l) in dead_arm: return "no way into this part of the dialogue"
    for c in chain(f,l):
        if re.match(r'(}? ?else )?if |} else if |while ',c) and (r:=why(c)): return r
calls={}; table=set()
byname=collections.defaultdict(list)
for k,(f,name,im,a,b) in enumerate(F): byname[name].append(k)
for name,ks in byname.items():
    real_=[(g,i,q) for g,i,q in sites[name] if not TABLE.match(SRC[g][i-1])]
    tabbed={q for g,i,q in sites[name] if TABLE.match(SRC[g][i-1])}
    for k in ks:
        if ran[k]: continue
        f,_,im,a,b=F[k]
        calls[k]=[(g,i,off_line(g,i)) for g,i,q in real_ if (q is None or q=='Self' and g==f or q==im or im in tabbed) and not H[g].get(i)==0 or (q is None or q==im or q=='Self' and g==f or im in tabbed) and H[g].get(i)==0]
alive={k for k in range(len(F)) if ran[k]}
while 1:
    n=len(alive)
    for k in calls:
        if k in alive: continue
        for g,i,off_ in calls[k]:
            o=inside[g].get(i)
            if not off_ and (o is None or o in alive) and o!=k: alive.add(k); break
    if len(alive)==n: break
for k in calls:
    if k not in alive:
        rs=[o for _,_,o in calls[k] if o]
        reason[k]=collections.Counter(rs).most_common(1)[0][0] if rs else ('nothing calls it' if not calls[k] else 'only called by code that never runs')
def line_reason(f,l):
    k=inside[f].get(l)
    if k in reason: return reason[k]
    return off_line(f,l)
tot=collections.Counter(); real=collections.defaultdict(list)
for f in H:
    for l,c in H[f].items():
        if c: continue
        r=line_reason(f,l); tot[r or 'open',f.split('/')[1]]+=1
        if not r:
            k=inside[f].get(l); real[f].append((l,k))
for k,v in tot.most_common(): print(v,k)
json.dump({f:[l for l,_ in v] for f,v in real.items()},open('target/open.json','w'))
o=[]
for f,v in real.items():
    c=collections.Counter(F[k][1]+('*' if not ran[k] else '') if k is not None else '?' for _,k in v); o.append((len(v),f.split('/port/')[1],c.most_common(6)))
for n,f,c in sorted(o,reverse=True)[:int((sys.argv[1:] or [40])[0])]: print(n,f,' '.join(f'{a}:{b}' for a,b in c))

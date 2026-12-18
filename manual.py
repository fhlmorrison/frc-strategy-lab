"""Create a reviewable .game draft from a text-layer FIRST manual or plain text."""
import argparse
import json
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).parent
ALIASES = {
    "leave":r"^LEAVE$", "L1":r"\bL1\b", "L2":r"\bL2\b", "L3":r"\bL3\b", "L4":r"\bL4\b",
    "processor":r"PROCESSOR", "net":r"\bNET\b", "park":r"\bPARK\b", "deep":r"deep cage", "shallow":r"shallow cage"
}


def extract(data):
    if data.startswith(b"%PDF"):
        process = subprocess.run(["pdftotext", "-layout", "-", "-"], input=data,
                                 capture_output=True, timeout=25)
        if process.returncode:
            raise ValueError("Could not read this PDF. Try a text export.")
        data = process.stdout
    text = data.decode("utf-8-sig")
    if not text.strip():
        raise ValueError("No text layer. Use an OCR or text export.")
    timing = {}
    for key, pattern in {
        'auto':r'(?:first|each MATCH is|AUTO\s*[:=])\s*(\d+) seconds',
        'win':r'^\s*Win\s+(\d+)\s*$', 'tie':r'^\s*Tie\s+(\d+)\s*$',
        'coverage':r'CORAL RP\s*[-–].*?at least (\d+) CORAL',
        'cooperation':r'Coopertition Bonus.*?at least (\d+) ALGAE',
        'finish':r'BARGE RP\s*[-–].*?at least (\d+) BARGE',
    }.items():
        hit = re.search(pattern,text,re.I|re.M)
        if hit:
            timing[key]=int(hit[1])
    tele=re.search(r'remaining\s+(\d+) minutes? and (\d+) seconds?',text,re.I)
    if tele:
        timing['tele']=int(tele[1])*60+int(tele[2])
    else:
        hit=re.search(r'TELEOP\s*[:=]\s*(\d+) seconds',text,re.I)
        if hit:
            timing['tele']=int(hit[1])
    if 'REBUILT BONUS RP thresholds' in text:
        for key in ('ENERGIZED','SUPERCHARGED','TRAVERSAL'):
            m=re.search(r'^\s*'+key+r' RP\s+(\d+)\s+\d+\s+\d+',text,re.M)
            if m:
                timing[key.lower()]=int(m[1])
        for key in ('Win','Tie'):
            m=re.search(r'^\s*'+key+r'\s+completing a MATCH.*?\s+(\d+)\s*$',text,re.M)
            if m:
                timing[key.lower()]=int(m[1])
    rows=[]
    for page,body in enumerate(text.split('\f'),1):
        columns=None
        for line in body.splitlines():
            header=re.search(r'\bAUTO\s+TELEOP\b',line,re.I)
            if header:
                columns=(header.start()+2,header.end()-3)
                continue
            if not columns:
                continue
            if re.search(r'\b(?:RP|Bonus|Violations|Tie|Win)\b',line,re.I):
                columns=None
                continue
            m=re.fullmatch(r'\s*(.*?\D)\s{2,}(\d+)(?:\s+(\d+))?\s*',line)
            if not m:
                continue
            label=' '.join(m[1].split())
            if not label or len(label)>100:
                continue
            if m[3]:
                a,t=int(m[2]),int(m[3])
            else:
                is_auto=abs(m.start(2)-columns[0])<abs(m.start(2)-columns[1])
                a,t=(int(m[2]),0) if is_auto else (0,int(m[2]))
            rows.append(dict(label=label,auto=a,tele=t,page=page))
    if not rows:
        raise ValueError("No readable AUTO / TELEOP scoring table found. Export the table as aligned text.")
    return timing,rows


def draft(data):
    rules,rows=extract(data)
    mapped={}
    for row in rows:
        for key,pattern in ALIASES.items():
            if re.search(pattern,row['label'],re.I):
                mapped[key]=row
    known=set(mapped)==set(ALIASES) and b'REEFSCAPE' in data.upper()
    # PDF streams can be compressed. Require all ten scoring labels and bonus signatures.
    known=known or (set(mapped)==set(ALIASES) and {'finish','coverage','cooperation'}<=rules.keys())
    notes=['Check detected points and times against the manual. A blank phase column counts as zero.']
    thresholds=['energized','supercharged','traversal']
    if (set(thresholds)<=rules.keys() and len(rows)==4 and
        all(label in row['label'] for label,row in zip(['active HUB','LEVEL 1','LEVEL 2','LEVEL 3'],rows)) and
        (rules.get('auto'),rules.get('tele'))==(20,140)):
        notes.append('2026 template supplies shifts, eight-ball loads, field, behavior and estimated costs. Regular event thresholds.')
        fuel,one,two,three=rows
        points={'fuel':(fuel['auto'],fuel['tele']), 'autoTower':(one['auto'],0),
                'T1':(0,one['tele']), 'T2':(0,two['tele']), 'T3':(0,three['tele'])}
        lines=(ROOT/'games/2026.game').read_text().splitlines()
        for i,line in enumerate(lines):
            x=line.split()
            if line.startswith('action ') and x[1] in points:
                x[2:4]=map(str,points[x[1]])
                lines[i]=' '.join(x)
            if line.startswith('rebuilt '):
                lines[i]='rebuilt '+' '.join(str(rules[k]) for k in thresholds)
    elif known:
        lines=(ROOT/'games/2025.game').read_text().splitlines()
        notes.append('2025 template supplies geometry, inventory, behavior, bonus logic and engineering estimates.')
        for i,line in enumerate(lines):
            x=line.split()
            if not x:
                continue
            if x[0]=='action':
                r=mapped[x[1]]
                x[2:4]=[str(r['auto']),str(r['tele'])]
            elif x[0]=='coverage_bonus':
                x[1]=str(rules.get('coverage',x[1]))
                x[3]=str(rules.get('cooperation',x[3]))
            elif x[0]=='finish_bonus':
                x[1]=str(rules.get('finish',x[1]))
            else:
                continue
            lines[i]=' '.join(x)
    else:
        if len(rows)>24:
            raise ValueError("Too many ambiguous rows. Supply only the scoring table and timing sections.")
        notes.append('Generic scaffold. Replace assumed field, resource pools, targets, dwell times, endgame, robot profiles and bonus rules before drawing conclusions.')
        lines=['# UNREVIEWED — remove after checking the scoring rows and assumptions.',
               'match 15 135 3 1','pool pieces 100','action idle 0 0 3 - 0 0']
        # Keep terminal and robot achievements out of the repeatable pickup loop.
        cycles,finishes,autos=[],[],[]
        terminal=False
        for i,r in enumerate(rows):
            label=r['label']
            terminal=bool(re.search(r'\b(climb\w*|park\w*|hang\w*|end\s*game|dock\w*|tower|cage|balance\w*)\b',label,re.I)
                          or terminal and re.search(r'\b(level|robot)\b',label,re.I))
            once=terminal or bool(re.search(r'\b(each robot|per robot|leave|mobility)\b',label,re.I))
            kind='finish' if terminal else 'once' if once else 'cycle'
            r['kind']=kind
            r['id']=f'A{i}'
            lines.extend([f"# A{i} p. {r['page']} {kind} — {label}",
                          f"action A{i} {r['auto']} {r['tele']} "+('3 -' if once else '100 pieces')+' 0 0'])
            if r['auto']:
                autos.append(i)
            if r['tele']:
                (finishes if once else cycles).append(i)
            if once:
                notes.append(f"A{i} is a possible one-time robot award. Verify eligibility, timing and cap.")
        cycles.sort(key=lambda i:rows[i]['tele'])
        auto=f"A{max(autos,key=lambda i:rows[i]['auto'])}:2" if autos else '-'
        priority=','.join(f'A{i}:2' for i in reversed(cycles)) or '-'
        low=f'A{cycles[0]}:2' if cycles else '-'
        targets=','.join(f'A{i}' for i in range(len(rows)))
        lines+= [f'robot Sample {auto} {priority} idle:1','field 16 8 .45',
                 'start pieces 6 2 6 4 6 6','source pieces .75 1 2 1 4 1 6',
                 'target idle 7 2 7 4 7 6',f'target {targets} 4 2 4 4 4 6',
                 'drive Sample .8 .5 4.5 5','quality Sample .9','policy utility',
                 f'base Sample {auto} {low} idle:1']
        for i in cycles[1:]:
            lines.append(f'capability Score{i} 30 200 - - A{i}:2 - -')
        for i in finishes:
            lines.append(f'capability Finish{i} 40 250 - finish - - A{i}:10:.8')
        for i in cycles[1:]:
            lines.append(f'burden Score{i} 2 .01 .01 .5 .25')
        for i in finishes:
            lines.append(f'burden Finish{i} 3 .01 .01 .6 .15')
        notes.append('Illustrative builds only. Verify shared space, costs, prerequisites, load limits, recycling, scoring windows and ranking points.')
        if len(cycles[1:])+len(finishes)>12:
            lines=[x for x in lines if not x.startswith(('capability ','burden '))]
            notes.append('Too many actions for automatic builds. Select up to 12 independent capabilities.')
    keys=['auto','tele','win','tie']
    if known:
        keys+=['finish','coverage','cooperation']
    for key in keys:
        if key not in rules:
            notes.append(f'{key} missing. Review template default.')
    for i,line in enumerate(lines):
        if line.startswith('match '):
            clock=[rules.get(k,v) for k,v in zip(keys,[15,135,3,1])]
            if not (0<=clock[0]<=300 and 1<=clock[1]<=600):
                raise ValueError('Invalid period lengths. Check the text layout.')
            lines[i]='match '+' '.join(map(str,clock))
    return dict(rules=rules,rows=rows,notes=notes,game='\n'.join(['# REVIEW DRAFT']+['# '+n for n in notes]+lines)+'\n')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('manual',type=Path)
    parser.add_argument('output',type=Path)
    args=parser.parse_args()
    result=draft(args.manual.read_bytes())
    with args.output.open('x') as f:
        f.write(result.pop('game'))
    print(json.dumps(result,indent=2))

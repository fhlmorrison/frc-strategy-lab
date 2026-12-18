"""Download public TBA qualification breakdowns and verify against event results."""
from pathlib import Path
import subprocess, re, time, csv
from bs4 import BeautifulSoup

here=Path(__file__).parent
cache=here/'cache'
cache.mkdir(exist_ok=True)
def load(route):
    p=cache/route.split('/')[-1]
    if not p.exists():
        time.sleep(.25)
        data=subprocess.check_output(['curl','-fsSL','--max-time','18','https://www.thebluealliance.com/'+route])
        p.write_bytes(data)
    return BeautifulSoup(p.read_bytes(),'lxml')

def pair(key):
    page=load('match/'+key)
    rows=[tr.select('td,th') for tr in page.select('tr')]
    def text(cell):return ' '.join(cell.stripped_strings)
    def idx(label):return next(i for i,row in enumerate(rows) if any(text(c)==label for c in row))
    for j in range(2):
        side=-1 if j else 0
        def cell(label):return rows[idx(label)][side]
        def num(c):return int(re.search(r'\d+',text(c))[0])
        leave=cell('Auto Leave').select('span[title]')
        teams=[x['title'] for x in leave]
        assert len(teams)==3
        end=[cell(f'Robot {i} Endgame') for i in range(1,4)]
        assert [x.span['title'] for x in end]==teams
        result=[key,j,*teams,*[int('glyphicon-ok' in x['class']) for x in leave],
                *[num(x) if text(x) else 0 for x in end]]
        for phase in ['Auto','Teleop']:
            start=idx(phase+' Coral Count')
            counts=[num(rows[start+i][-2 if j else 1]) for i in reversed(range(4))]
            if phase=='Teleop':counts=counts[:1]+[x-y for x,y in zip(counts[1:],result[-3:])]
            assert sum(x*y for x,y in zip(counts,[3,4,6,7] if phase=='Auto' else [2,3,4,5]))==num(cell(phase+' Coral Points'))
            result+=counts
        yield result+[num(cell(k)) for k in ['Processor Algae Count','Net Algae Count','Barge Points','Foul Points','Total Score','Ranking Points']]

if __name__=='__main__':
    with (here/'matches.csv').open('w') as f:
        out=csv.writer(f)
        out.writerow('key side t1 t2 t3 leave1 leave2 leave3 end1 end2 end3 a1 a2 a3 a4 l1 l2 l3 l4 processor net barge foul total rp'.split())
        for event in ['2025miket','2025casj','2025mike2']:
            try: page=load('event/'+event)
            except subprocess.CalledProcessError:continue
            keys={}
            for row in page.select('tr'):
                dots=row.select('svg[data-match][data-team]')
                if len(dots)==6 and '_qm' in dots[0]['data-match']:
                    keys[dots[0]['data-match']]=[x['data-team'][3:] for x in dots]
            print(event,len(keys),flush=True)
            for key,teams in keys.items():
                try:
                    sides=list(pair(key))
                    assert sides[0][2:5]+sides[1][2:5]==teams
                    out.writerows(sides);f.flush()
                except Exception as e:print(key,repr(e),flush=True)

"""Cache public TBA pages only. No scores are used to construct the simulator."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'calibration'))
from fetch import load
EVENTS=['2026miche','2026miken','2026casnv']

def schedule(event):
    page=load('event/'+event)
    keys={}
    for row in page.select('tr'):
        dots=row.select('svg[data-match][data-team]')
        if len(dots)==6 and '_qm' in dots[0]['data-match']:
            keys[dots[0]['data-match']]=[x['data-team'][3:] for x in dots]
    assert keys
    return keys

if __name__=='__main__':
    for event in EVENTS:
        keys=schedule(event)
        print(event,len(keys),flush=True)
        for key in keys:
            try:load('match/'+key)
            except Exception as exc:print(key,exc,flush=True)

def pair(key,teams):
    page=load('match/'+key)
    rows=[row.select('td,th') for row in page.select('tr')]
    text=lambda c:' '.join(c.stripped_strings)
    lookup={text(r[1]):r for r in rows if len(r)==3}
    for side in range(2):
        cell=lambda k:lookup[k][2*side]
        num=lambda k:int(text(cell(k)))
        lineup=teams[side*3:side*3+3]
        auto=cell('Auto Tower').select('span[title]')
        end=[cell(f'Robot {i} Endgame').span for i in range(1,4)]
        assert [x['title'] for x in auto]==[x['title'] for x in end]==lineup,key
        climbs=[int('glyphicon-ok' in x['class']) for x in auto]
        levels=[0 if text(x)=='None' else int(text(x).split()[1]) for x in end]
        fuel=[num('Teleop Fuel Points'),num('Auto Fuel')]
        tower=num('Total Tower Points')
        assert sum(fuel)==num('Total Fuel Points'),key
        assert tower==min(2,sum(climbs))*15+sum(levels)*10,key
        score=num('Total Score')
        assert score==sum(fuel)+tower+num('Foul Points')+num('Adjustments'),key
        yield [key,side,*lineup,*fuel,*climbs,*levels,tower,score,int(text(cell('Ranking Points')).split()[0])]

if __name__=='__main__':
    import csv
    with Path(__file__).with_name('matches.csv').open('w') as f:
        out=csv.writer(f)
        out.writerow('key side team1 team2 team3 tele auto climb1 climb2 climb3 level1 level2 level3 tower score rp'.split())
        for event in EVENTS:
            for key,lineup in sorted(schedule(event).items(),key=lambda x:int(x[0].split('_qm')[1])):
                out.writerows(pair(key,lineup))

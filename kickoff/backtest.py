"""Select one delay scale on training events and score untouched event rows separately."""
import argparse
import csv
import json
import sys
from pathlib import Path
from statistics import mean, quantiles

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from kickoff import vary,simulate


def summarize(scores):
    q=quantiles(scores,n=10,method='inclusive')
    return [mean(scores),q[0],q[4],q[8]]


def distance(left,right):
    return mean(abs(a-b) for a,b in zip(left,right))


def actual(path,events):
    values=[]
    with path.open() as f:
        for row in csv.DictReader(f):
            if row['key'].split('_')[0] not in events:
                continue
            if 'foul' in row:
                values.append(int(row['total'])-int(row['foul']))
            else:
                values.append(sum(int(row[k]) for k in ('auto','tele','tower')))
    return summarize(values)


def fit(src,target,n):
    trials={}
    for scale in (.5,.75,1.,1.5,2.,3.,4.):
        sample=simulate(vary(src,{'delay':scale}),n,73,'--sample')
        values=summarize([int(r['score']) for r in csv.DictReader(sample.splitlines())])
        trials[scale]=distance(values,target)
    return min(trials,key=trials.get),trials


def run(source,matches,training,holdout,out,n):
    if set(training)&set(holdout):
        raise ValueError('Training and evaluation events overlap')
    out.mkdir(exist_ok=False,parents=True)
    src=source.read_text()
    target=actual(matches,training)
    scale,errors=fit(src,target,n)
    selected=vary(src,{'delay':scale})
    (out/'fitted.game').write_text(selected)
    (out/'selection.json').write_text(json.dumps(dict(training=training,target=target,
        delay_scale=scale,training_errors=errors,trials=n),indent=2))
    # Freeze both independent simulation draws before reading evaluation outcomes.
    predictions={}
    for name,game in [('original',src),('fitted',selected)]:
        sample=simulate(game,n,817,'--sample')
        predictions[name]=summarize([int(r['score']) for r in csv.DictReader(sample.splitlines())])
    (out/'predictions.json').write_text(json.dumps(predictions,indent=2))
    observed=actual(matches,holdout)
    with (out/'evaluation.csv').open('w') as f:
        writer=csv.writer(f)
        writer.writerow(['source','mean','p10','p50','p90','mean_abs_summary_error'])
        for name,values in {**predictions,'+'.join(holdout):observed}.items():
            writer.writerow([name,*[round(v,3) for v in values],round(distance(values,observed),3)])


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output',type=Path)
    parser.add_argument('--trials',type=int,default=500)
    args=parser.parse_args()
    for year,game,folder,train,test in [
        ('2025','2025-calibrated','calibration',['2025miket','2025mike2'],['2025casj']),
        ('2026','2026-strategy','validation26',['2026miche','2026miken'],['2026casnv'])]:
        run(Path('games',game+'.game'),Path(folder,'matches.csv'),train,test,args.output/year,args.trials)

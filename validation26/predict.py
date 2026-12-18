"""Run from repo root after simulating. No event inputs."""
import csv
from pathlib import Path
from statistics import mean

folder=Path(__file__).parent
def predict():
    with (folder/'builds.csv').open() as f:
        builds={frozenset([] if r[1]=='Base' else r[1].split('+')):float(r[6])
                for r in csv.reader(f) if r[0]=='build'}
    costs={}
    for line in Path('games/2026.game').read_text().splitlines():
        x=line.split()
        if line.startswith('capability '):
            costs[x[1]]=[int(x[2]),int(x[3])]
        if line.startswith('burden '):
            h=costs[x[1]][0]
            m,s=map(float,x[-2:])
            costs[x[1]]+=[float(x[2]),h*m,h*s,h*(1-m-s)]
    with (folder/'predictions.csv').open('w') as f:
        out=csv.writer(f)
        out.writerow(['capability','rp','rp_per_10h'])
        for k,c in costs.items():
            v=mean(v-builds[b-{k}] for b,v in builds.items() if k in b)
            out.writerow([k,round(v,5),round(10*v/c[0],5)])
    def fits(b):
        return all(sum(costs[k][i] for k in b)<=lim for i,lim in enumerate([120,800,12,75,35,35]))
    print(sorted([(v,sorted(b)) for b,v in builds.items() if fits(b)],reverse=True)[:4])
if __name__=='__main__':
    predict()

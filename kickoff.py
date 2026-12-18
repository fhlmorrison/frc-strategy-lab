"""Preseason scenario study. No network or event inputs."""
import argparse
import csv
import hashlib
import json
import math
import statistics as stats
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
LIMITS = dict(hours=120, parts=800, mechanical=75, software=35, test=35, kg=12)
SCENARIOS = {
    'Nominal': {},
    'Lower accuracy': {'quality': -0.12},
    'Slower pickup': {'intake': 0.60},
    'Slower scoring': {'scoring': 0.60},
    'Harder finish': {'finish': -0.25},
    'Slower drive': {'speed': 0.75},
}


def fields(source):
    for line in source.splitlines():
        tokens = line.split('#')[0].split()
        if tokens:
            yield tokens


def vary(source, changes):
    allowed = {'quality','intake','scoring','finish','speed','delay'}
    if changes.keys()-allowed or any(not math.isfinite(v) or
            (k not in ('quality','finish') and v <= 0) for k,v in changes.items()):
        raise ValueError('Invalid scenario parameters')
    def adjust(step, finish=False):
        if step == '-':
            return step
        name, duration, *chance = step.split(':')
        if finish:
            p = float(chance[0]) if chance else 1
            return f'{name}:{duration}:{min(1,max(0,p+changes.get("finish",0)))}'
        return ':'.join([name,str(max(1,round(int(duration)/changes.get('scoring',1)))),*chance])

    flow = any(x[0]=='strategy' for x in fields(source))
    lines = []
    for x in fields(source):
        if x[0]=='quality':
            x[2]=str(min(1,max(0,float(x[2])+changes.get('quality',0))))
        if x[0]=='drive':
            x[4]=str(float(x[4])*changes.get('speed',1))
        if x[0]=='rates':
            x[2]=str(float(x[2])*changes.get('delay',1))
        if x[0]=='flow':
            for j,key in [(3,'intake'),(4,'scoring')]:
                x[j]=str(float(x[j])*changes.get(key,1))
        if x[0]=='source' and not flow:
            if len(x)==8:
                x.insert(2,'0.75')
            x[2]=str(float(x[2])/changes.get('intake',1))
        if x[0] in ('base','robot','capability'):
            if not flow:
                j=6 if x[0]=='capability' else 3
                x[j]=','.join(adjust(step) for step in x[j].split(','))
            x[-1]=adjust(x[-1],True)
        lines.append(' '.join(x))
    return '\n'.join(lines)+'\n'


def resources(source, estimates):
    costs={}
    for x in fields(source):
        if x[0]=='capability':
            h,d=estimates.get(x[1],x[2:4])
            if not (math.isfinite(float(h)) and math.isfinite(float(d)) and float(h)>0 and float(d)>=0):
                raise ValueError('Invalid capability estimates')
            costs[x[1]]=[float(h),float(d),0,0,0,0]
        if x[0]=='burden':
            h,d=costs[x[1]][:2]
            m,s=map(float,x[-2:])
            costs[x[1]]=[h,d,h*m,h*s,h*(1-m-s),float(x[2])]
    return costs


def simulate(source,n,seed,mode='--kickoff'):
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)/'scenario.game'
        path.write_text(source)
        return subprocess.check_output([ROOT/'target/release/frcsim',path,str(n),str(seed),mode],
                                       cwd=tmp,text=True)


def analyze(samples, costs, limits):
    def usage(k):
        parts=[] if k=='Base' else k.split('+')
        return [sum(costs[c][i] for c in parts) for i in range(6)]
    keys=list(next(iter(samples.values())))
    if any(list(s)!=keys for s in samples.values()):
        raise ValueError('Scenario catalogs differ')
    feasible=[k for k in keys if all(u<=l+1e-8 for u,l in zip(usage(k),limits))]
    if len(feasible)<2:
        raise ValueError('No upgrade fits. Review the budget, resource limits and catalog.')
    scores={tag:{k:stats.mean(s[k]) for k in feasible} for tag,s in samples.items()}
    best={tag:max(v.values()) for tag,v in scores.items()}
    def risk(k):
        return max(best[tag]-v[k] for tag,v in scores.items())
    ranked=sorted(feasible,key=lambda k:(risk(k),-stats.mean(v[k] for v in scores.values()),usage(k)))
    pick=ranked[0]
    scenarios=[]
    for tag,v in scores.items():
        winner=max(feasible,key=v.get)
        delta=[a-b for a,b in zip(samples[tag][pick],samples[tag]['Base'])]
        scenarios.append(dict(name=tag,winner=winner,rp=v[pick],loss=best[tag]-v[pick],
                              gain=stats.mean(delta),error=1.96*stats.stdev(delta)/math.sqrt(len(delta))))
    # Cost of omitting each capability after re-optimizing the remaining design.
    effects=[]
    for c in costs:
        if not any(c in k.split('+') for k in feasible):
            continue
        losses=[best[tag]-max(v[k] for k in feasible if c not in k.split('+')) for tag,v in scores.items()]
        effects.append(dict(name=c,min=min(losses),max=max(losses),mean=stats.mean(losses)))
    return dict(choice=pick,limits=dict(zip(LIMITS,limits)),usage=dict(zip(LIMITS,usage(pick))),
                feasible=len(feasible),worst=risk(pick),scenarios=scenarios,
                capabilities=sorted(effects,key=lambda x:-x['mean']),scores=scores)


def study(source,n,seed,limits=None,estimates=None,scenarios=None):
    if n<2 or not any(x[0]=='base' for x in fields(source)):
        raise ValueError('A reviewed base and at least two trials are required.')
    if '# UNREVIEWED' in source:
        raise ValueError('Resolve the manual review checklist before comparing builds.')
    limits=limits if limits is not None else list(LIMITS.values())
    if len(limits)!=6 or not all(math.isfinite(x) and x>=0 for x in limits):
        raise ValueError('Invalid resource limits')
    if estimates is not None and not isinstance(estimates,dict):
        raise ValueError('Expected estimates keyed by capability')
    costs=resources(source,estimates or {})
    scenarios=scenarios or SCENARIOS
    samples={}
    for tag,changes in scenarios.items():
        rows=csv.reader(simulate(vary(source,changes),n,seed).splitlines())
        samples[tag]={r[0]:list(map(float,r[1:])) for r in rows}
    result=analyze(samples,costs,limits)
    for x in fields(source):
        if x[0]=='resource':
            key=x[1]
            if key in LIMITS:
                raise ValueError('Resource name already used by the planner')
            result['limits'][key]=float(x[2])
            result['usage'][key]=sum(float(v[3]) for v in fields(source) if v[0]=='uses'
                    and v[2]==key and v[1] in result['choice'].split('+'))
    result.update(seed=seed,trials=n,assumptions=scenarios,estimates=estimates or {},
                  season_sha256=hashlib.sha256(source.encode()).hexdigest(),
                  engine_sha256=hashlib.sha256((ROOT/'target/release/frcsim').read_bytes()).hexdigest())
    return result


def report(r):
    out=['# Kickoff study','',f"**{r['choice']}** minimizes the largest RP gap to each scenario winner across {r['feasible']} feasible designs.",
         f"Worst estimated gap {r['worst']:.3f} RP. Seed {r['seed']}, {r['trials']} matched trials per build per scenario.",
         '', ' · '.join(f'{k} {v:g}/{r["limits"][k]:g}' for k,v in r['usage'].items()),'',
         '| Scenario | Winner | Chosen RP | Gap | Gain vs base ± 1.96 SE |','|---|---|---:|---:|---:|']
    for s in r['scenarios']:
        out.append(f"| {s['name']} | {s['winner']} | {s['rp']:.3f} | {s['loss']:.3f} | {s['gain']:+.3f} ± {s['error']:.3f} |")
    out+=['','## RP lost if omitted after redesign','','| Capability | Minimum | Mean | Maximum |','|---|---:|---:|---:|']
    for c in r['capabilities']:
        out.append(f"| {c['name']} | {c['min']:.3f} | {c['mean']:.3f} | {c['max']:.3f} |")
    p=max(r['scenarios'],key=lambda s:s['loss'])
    if p['loss']>0:
        out+=['',f"Prototype priority — test the assumption behind **{p['name']}** against **{p['winner']}**."]
    out+=['','Scenarios are stress tests with no assigned probabilities. Paired intervals describe match sampling only. Selection and model errors can be larger.']
    return '\n'.join(out)+'\n'


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('game',type=Path)
    p.add_argument('output',type=Path)
    p.add_argument('--trials',type=int,default=100)
    p.add_argument('--seed',type=int,default=42)
    p.add_argument('--resources',type=Path)
    p.add_argument('--config',type=Path)
    a=p.parse_args()
    src=a.game.read_text()
    if a.resources:
        src+='\n'+a.resources.read_text()
    opts=json.loads(a.config.read_text()) if a.config else {}
    if a.output.exists():
        p.error('Choose a new output folder to preserve the existing predictions')
    r=study(src,a.trials,a.seed,**opts)
    a.output.mkdir(parents=True,exist_ok=False)
    (a.output/'season.game').write_text(src)
    (a.output/'predictions.json').write_text(json.dumps(r,indent=2))
    (a.output/'REPORT.md').write_text(report(r))
    print(report(r))

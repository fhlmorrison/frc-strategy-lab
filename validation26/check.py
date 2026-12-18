"""Compare frozen marginal RP with early production vs later RP differential."""
import csv
from pathlib import Path
import numpy as np
from scipy.optimize import nnls
from scipy.stats import spearmanr

folder=Path(__file__).parent
with (folder/'predictions.csv').open() as f:
    names,prior,_=zip(*list(csv.reader(f))[1:])
prior=np.array(prior,float)
with (folder/'matches.csv').open() as f:
    rows=list(csv.reader(f))[1:]

def check(a):
    mid=len(a)//4*2
    teams=np.unique(a[:mid,1:4])
    assert np.isin(a[:,1:4],teams).all()
    slots=a[:,1:4,None]==teams
    M=slots.sum(1)
    design=np.vstack([M[:mid],np.eye(len(teams))])
    fuels=[nnls(design,np.r_[v,np.zeros(len(teams))])[0] for v in a[:mid,4:6].T]
    rates=[a[:mid,6:9]]+[a[:mid,9:12]==k for k in (1,2,3)]
    profiles=np.column_stack(fuels+[(slots[:mid]*r[:,:,None]).sum((0,1))/M[:mid].sum(0) for r in rates])
    late=np.column_stack((M[mid:]@profiles,a[mid:,-1]))
    print('early climbs',*[int(r.sum()) for r in rates])
    return late[::2]-late[1::2]

def slopes(x,y):
    return np.linalg.solve(x.T@x+5*np.eye(x.shape[1]),x.T@y)

def report(tag,d):
    x,y=d[:,:-1],d[:,-1]
    ok=x.std(0)>1e-6
    z=x[:,ok]/x[:,ok].std(0)
    coef=slopes(z,y)
    rng=np.random.default_rng(46)
    draws=np.array([slopes(z[i],y[i]) for i in rng.integers(len(y),size=(2000,len(y)))])
    lo,hi=np.percentile(draws,[2.5,97.5],axis=0)
    print(tag,len(y),'rho',round(float(spearmanr(prior[ok],coef).statistic),3))
    for k,b,l,h in zip(np.array(names)[ok],coef,lo,hi):
        print(k,*np.round([b,l,h],3))

def summary(a):
    fuel=a[:,4]+a[:,5]
    tower=a[:,-3]
    print('mean fuel/tower/clean, bonus %',np.round([fuel.mean(),tower.mean(),(fuel+tower).mean(),
          100*(fuel>=100).mean(),100*(fuel>=360).mean(),100*(tower>=50).mean()],2))

if __name__=='__main__':
    for red,blue in zip(rows[::2],rows[1::2]):
        assert red[0]==blue[0]
        for r,opp in ((red,blue),(blue,red)):
            fuel=int(r[5])+int(r[6])
            margin=int(r[-2])-int(opp[-2])
            bonus=(fuel>=100)+(fuel>=360)+(int(r[-3])>=50)
            assert int(r[-1])==bonus+(3 if margin>0 else int(margin==0)),r[0]
    samples=[]
    for event in sorted(set(r[0].split('_')[0] for r in rows)):
        a=np.array([r[1:] for r in rows if r[0].startswith(event+'_')],int)
        assert np.all(a[:,0]==np.arange(len(a))%2)
        summary(a)
        samples.append(check(a))
        report(event,samples[-1])
    report('pooled',np.vstack(samples))
    a=np.array([r[1:] for r in rows],int)
    summary(a)
    print('actual auto and L1–3',a[:,6:9].sum(),[int((a[:,9:12]==k).sum()) for k in (1,2,3)])
    s=np.loadtxt(folder/'sample.csv',delimiter=',',skiprows=1)
    print('simulation',np.round([s[:,5].mean(),(s[:,0]-s[:,5]).mean(),s[:,0].mean(),*s[:,2:5].mean(0)*100],2))

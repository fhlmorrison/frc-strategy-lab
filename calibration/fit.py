"""Run from project root after cargo build --release. Only the Michigan data tunes parameters."""
import csv, io, subprocess
from pathlib import Path
import numpy as np
from scipy.optimize import nnls

folder=Path('calibration')
events=['2025miket','2025mike2','2025casj']
def read():
    with (folder/'matches.csv').open() as f:
        rows=list(csv.reader(f))[1:]
    result={}
    for e in events:
        rec=sorted([r for r in rows if r[0].startswith(e+'_')],key=lambda r:int(r[0].split('qm')[1]))
        a=np.array([r[1:] for r in rec],float)
        assert all(x[0]==y[0] for x,y in zip(rec[::2],rec[1::2]))
        assert np.all(a[:,0]==np.arange(len(a))%2)
        assert np.all(a[:,20]==a[:,7:10].sum(1))
        assert np.all(a[:,22]-a[:,21]==a[:,20]+3*a[:,4:7].sum(1)+a[:,10:20]@[3,4,6,7,2,3,4,5,6,4])
        result[e]=a
    return result

def profiles(a):
    # Columns are teams. Ridge shrinkage toward the event mean stabilizes sparse assignments.
    teams=np.unique(a[:,1:4])
    mask=a[:,1:4,None]==teams
    X=mask.sum(1)
    y=a[:,10:20]
    reg=2**.5
    rates=np.array([nnls(np.vstack([X,reg*np.eye(len(teams))]),np.r_[v,np.full(len(teams),reg*v.mean()/3)])[0] for v in y.T]).T
    counts=mask.sum((0,1))
    direct=np.array([(mask*v[:,:,None]).sum((0,1))/counts for v in [a[:,4:7],a[:,7:10]==2,a[:,7:10]==6,a[:,7:10]==12]]).T
    return teams,np.c_[direct,rates]

def actual(a):
    return np.c_[a[:,22]-a[:,21],a[:,20],a[:,4:7].sum(1),a[:,10:14].sum(1)+a[:,14:18].sum(1),a[:,18],a[:,19]]
def sample(game,n,seed):
    data=subprocess.check_output(['target/release/frcsim',game,str(n),str(seed),'--sample'])
    x=np.loadtxt(io.BytesIO(data),delimiter=',',skiprows=1)
    return np.c_[x[:,0:2],x[:,5],x[:,6:10].sum(1),x[:,10:12]]

def write_game(P,scale):
    source=Path('games/2025.game').read_text().splitlines()
    lines=[x for x in source if not x.startswith(('robot ','quality ','drive ','base ','capability ','burden ','#'))]
    lines+=['population']
    delays=scale*np.maximum(0,103/np.maximum(.6,P[:,8:].sum(1))-8)
    for i,p in enumerate(P):
        leave,park,shallow,deep=p[:4]
        auto=p[4:8]
        prob=auto.sum()/.96
        seq=[f'leave:1:{leave:.6f}']
        for j in range(2):
            if prob>j:seq.append(f'L{auto.argmax()+1}:2:{min(1,prob-j):.6f}')
        # Approximate a team's mixed finish outcomes with a single endgame policy.
        points=2*park+6*shallow+12*deep
        label,seconds,value=('deep',14,12) if deep>0 else (('shallow',9,6) if shallow>0 else ('park',1,2))
        end=f'{label}:{seconds}:{min(1,points/(value*.85)):.6f}'
        weights=','.join(f'{w:.7f}' for w in p[8:]/p[8:].sum())
        lines.extend([f'robot R{i} '+','.join(seq)+' L1:1,L2:2,L3:3,L4:3,processor:2,net:2 '+end,
                      f'drive R{i} .80 .50 4.5 5',f'quality R{i} .96',f'rates R{i} {delays[i]:.4f} {weights}'])
    mid=np.argsort(delays)[len(P)//2]
    lines+=[f'base R{mid} leave:1:{P[:,0].mean():.6f},L1:2 L1:1 park:1:.99']
    lines.extend(x for x in source if x.startswith(('capability ','burden ')))
    Path('games/2025-calibrated.game').write_text('\n'.join(lines)+'\n')
    return delays

if __name__=='__main__':
    data=read()
    names=[];profiles_by_event=[]
    for event in events[:2]:
        teams,p=profiles(data[event])
        names.extend((event,int(t)) for t in teams)
        profiles_by_event.append(p)
    P=np.vstack(profiles_by_event)
    train=actual(np.vstack([data[e] for e in events[:2]]))
    game='games/2025-calibrated.game'
    lo,hi=.1,3.
    for _ in range(6):
        scale=(lo+hi)/2
        write_game(P,scale)
        mean=sample(game,150,474)[:,0].mean()
        print('training',scale,mean,flush=True)
        if mean>train[:,0].mean():lo=scale
        else:hi=scale
    delay=write_game(P,(lo+hi)/2)
    with (folder/'parameters.csv').open('w') as f:
        out=csv.writer(f)
        out.writerow('event team leave park shallow deep auto1 auto2 auto3 auto4 tele1 tele2 tele3 tele4 processor net effective_delay_s'.split())
        for (e,t),p,d in zip(names,P,delay):out.writerow([e,t,*np.round(p,5),round(d,4)])
    with (folder/'validation.csv').open('w') as f:
        out=csv.writer(f)
        out.writerow('sample alliances score sd p10 median p90 barge leave coral processor net'.split())
        for label,v in [('training',train),('original',sample('games/2025.game',500,876)),('calibrated',sample(game,500,876)),('holdout',actual(data[events[2]]))]:
            row=[label,len(v),*np.round(np.r_[v[:,0].mean(),v[:,0].std(),np.percentile(v[:,0],[10,50,90]),v[:,1:].mean(0)],3)]
            out.writerow(row)
            print(row)

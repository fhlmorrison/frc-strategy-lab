"""External check using early-match production as a proxy for capability."""
from fit import *
from scipy.stats import spearmanr
options={x[1]:(int(x[2]),int(x[3])) for x in map(str.split,Path('games/2025.game').read_text().splitlines()) if x and x[0]=='capability'}
def builds(path):
    with open(path) as f:
        return {frozenset(r[1].split('+') if r[1]!='Base' else []):float(r[6]) for r in csv.reader(f) if r[0]=='build'}
def effects(b):
    return np.array([np.mean([v-b[s-{k}] for s,v in b.items() if k in s and s-{k} in b]) for k in options])

def check(a):
    mid=len(a)//4*2
    early,late=a[:mid],a[mid:]
    teams,p=profiles(early)
    # L2/L3/L4, processor, net, shallow, deep. TBA does not identify second auto pieces.
    v=p[:,[9,10,11,12,13,2,3]]
    features=((late[:,1:4,None]==teams).sum(1)@v)
    assert np.isin(late[:,1:4],teams).all()
    X=features[::2]-features[1::2]
    y=late[::2,-1]-late[1::2,-1]
    return X,y
def slopes(x,y):
    # Joint ridge regression in standardized units. Sign-symmetric red vs blue.
    return np.linalg.solve(x.T@x+np.eye(x.shape[1])*5,x.T@y)
def test(events_used,tag):
    samples=[check(data[e]) for e in events_used]
    X,y=[np.concatenate(v) for v in zip(*samples)]
    valid=np.std(X,axis=0)>1e-6
    z=X[:,valid]/np.std(X[:,valid],axis=0)
    coef=slopes(z,y)
    rng=np.random.default_rng(46)
    draws=np.array([slopes(z[i],y[i]) for i in rng.integers(len(y),size=(2000,len(y)))])
    lower,upper=np.percentile(draws,[2.5,97.5],axis=0)
    print(tag,len(y),'matches',np.array(list(options)[:-1])[valid])
    print('coefficients',coef.round(3),'intervals',lower.round(3),upper.round(3))
    for v in (original,calibrated):
        print('Spearman',spearmanr(v[:-1][valid],coef).statistic)
    with (folder/(tag+'.csv')).open('w') as f:
        out=csv.writer(f)
        out.writerow(['capability','prior_rp','calibrated_rp','calibrated_per_10h','observed_rp_per_sd','lo','hi'])
        j=0
        for i,k in enumerate(options):
            obs=['','','']
            if i<len(valid) and valid[i]:
                obs=np.round([coef[j],lower[j],upper[j]],4);j+=1
            out.writerow([k,*np.round([original[i],calibrated[i],10*calibrated[i]/options[k][0]],4),*obs])
if __name__=='__main__':
    data=read()
    original=effects(builds('capability-results.csv'))
    b=builds(folder/'builds.csv')
    calibrated=effects(b)
    print(original,calibrated)
    test(events[-1:],'holdout')
    test(events,'pooled')
    for hours,dollars in [(35,240),(70,430),(120,800),(175,1000),(250,1500)]:
        print(hours,max((v,sorted(s)) for s,v in b.items() if sum(options[k][0] for k in s)<=hours and sum(options[k][1] for k in s)<=dollars))

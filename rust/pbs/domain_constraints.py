"""Stateless additions to a plane or axial track with optional soluble partners."""
import math
import os

mode = os.environ['CONSTRAINT']
assert mode in ('flat','combined','axial','axial_bulk')
axial = mode.startswith('axial')
variants = ('fast','slow')
box = (12,12,8)
specs = [[('U',0,10),('G',0,6)],[('E',0,8)]]
if axial:
    variants += ('near_y','near_z')
    box = (48,4,4)
    specs = [[('U',0,7),('G',0,4)],[('E',0,6)]]
channels = [('B','D',1), ('U','B',2.5), ('G','U',1.5), ('G','D',1.65),
            ('E','U',1.5), ('E','D',1.8)]


def constrained(k):
    if axial:
        return mode=='axial' or k!='U'
    return mode=='flat' or k in 'BGE'


def track(case):
    return (.125 if case=='near_y' else 0., .125 if case=='near_z' else 0.)


def different_tracks(order,p,q):
    return (axial and constrained(order[p[0]]) and constrained(order[q[0]])
            and p[2][1:]!=q[2][1:])


def prepare(folder,base):
    for k in 'BDUGE':
        t = (base/'B.mol').read_text().replace('Name = B','Name = '+k)
        if axial and constrained(k):
            t = t.replace('D = [5.0,5.0,5.0]','D = [1.1,0,0]\nisPromoter=true')
        elif constrained(k):
            t = t.replace('D = [5.0,5.0,5.0]','D = [1.1,1.1,0]\nisLipid=true')
        (folder/f'{k}.mol').write_text(t)
    for case in variants:
        def pair(i,on,off,full=True):
            a,b,r = channels[i]
            text = f'{a}(x) + {b}(x) <-> {a}(x!1).{b}(x!1)\nonRate3Dka={on}\noffRatekb={off}\n'
            return text+(f'sigma={r}\nobserveLabel=pairs\n\n' if full else '')
        def write(key,rows,extra=''):
            (folder/f'{case}{key}.inp').write_text(extra+'start reactions\n'+rows+'end reactions\n')
        y,z = track(case) if axial else (0.,-box[2]/2)
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{y:8.3f}{z:8.3f}\n'
            for i,(k,x) in enumerate(zip('BD',(-.5,.5)))))
        text=f'''start parameters
nItr=11
timeStep=0.1
timeWrite=1
trajWrite=1
restartWrite=1
assocDissocWrite=true
end parameters
start boundaries
WaterBox=[{','.join(map(str,box))}]
end boundaries
start molecules
B:1
D:1
end molecules
'''
        write('',pair(0,1e7 if case=='fast' else 1,2e6),text)
        write('-rate',pair(0,190,0,False))
        write('-change',pair(1,320,3e6,False))
        for key,spec,indices in zip(('-add','-more'),specs,[(1,2,3),(4,5)]):
            molecules = ''.join(f'{k}:{n}\n' for k,_,n in spec)
            write(key,''.join(pair(i,200,2e6) for i in indices),
                  f'start molecules\n{molecules}end molecules\n')
        write('-last',pair(0,250,3e6,False))


def rules(batch):
    return [(a+'0',b+'0',r,False) for a,b,r in channels[:(1,4,6)[batch]]]


def draw(k,rng):
    x,y,z = box
    if axial and constrained(k):
        return x*next(rng)-x/2,0.,0.
    return (x*next(rng)-x/2, y*next(rng)-y/2, -z/2 if constrained(k) else z*next(rng)-z/2)


def check(frame,order,stats,case):
    for i,(kind,_,p,j) in frame.items():
        assert all(abs(a)<=s/2+1e-12 for a,s in zip(p,box))
        if axial and constrained(order[kind]):
            assert p[1:]==(track(case) if i<2 else (0.,0.))
        elif constrained(order[kind]):
            assert p[2]==-box[2]/2
        if j is not None:
            assert not different_tracks(order,frame[i],frame[j])
            if axial and i<j and (not constrained(order[kind]) or not constrained(order[frame[j][0]])):
                stats['mixed_frames']+=1
        if j is not None and i<j and j>=2:
            stats['bound_frames']+=1
            assert math.dist(p,frame[j][2])>0

"""Stateless additions to a lower plane with optional soluble partners."""
import math
import os

mode = os.environ['CONSTRAINT']
assert mode in ('flat','combined')
variants = ('fast','slow')
box = (12,12,8)
specs = [[('U',0,10),('G',0,6)],[('E',0,8)]]
channels = [('B','D',1), ('U','B',2.5), ('G','U',1.5), ('G','D',1.65),
            ('E','U',1.5), ('E','D',1.8)]


def constrained(k):
    return mode=='flat' or k in 'BGE'


def prepare(folder,base):
    for k in 'BDUGE':
        t = (base/'B.mol').read_text().replace('Name = B','Name = '+k)
        if constrained(k):
            t = t.replace('D = [5.0,5.0,5.0]','D = [1.1,1.1,0]\nisLipid=true')
        (folder/f'{k}.mol').write_text(t)
    for case in variants:
        def pair(i,on,off,full=True):
            a,b,r = channels[i]
            text = f'{a}(x) + {b}(x) <-> {a}(x!1).{b}(x!1)\nonRate3Dka={on}\noffRatekb={off}\n'
            return text+(f'sigma={r}\nobserveLabel=pairs\n\n' if full else '')
        def write(key,rows,extra=''):
            (folder/f'{case}{key}.inp').write_text(extra+'start reactions\n'+rows+'end reactions\n')
        (folder/f'{case}.txt').write_text(''.join(
            f'ATOM  {i+1:5} COM    {k} {i+1:5}    {x:8.3f}{0:8.3f}{-box[2]/2:8.3f}\n'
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
    return (x*next(rng)-x/2, y*next(rng)-y/2, -z/2 if constrained(k) else z*next(rng)-z/2)


def check(frame,order,stats):
    for i,(kind,_,p,j) in frame.items():
        assert all(abs(a)<=s/2+1e-12 for a,s in zip(p,box))
        if constrained(order[kind]):
            assert p[2]==-box[2]/2
        if j is not None and i<j and j>=2:
            stats['bound_frames']+=1
            assert math.dist(p,frame[j][2])>0

// Exercise production rotations without placement, probability or acceptance.
#include "reactions/association/association.hpp"
#include "math/rand_gsl.hpp"
#include <iomanip>
#include <iostream>

gsl_rng *r = nullptr;
long long randNum = 0;
unsigned long totMatches = 0;

static void emit(const std::vector<Molecule>& points) {
    for (const auto& p: points) {
        for (auto v: {p.tmpComCoord, p.tmpICoords[0], p.tmpICoords[1]}) {
            std::cout << v.x << ' ' << v.y << ' ' << v.z << '\n';
        }
    }
}

int main(){
    std::cout << std::setprecision(17);
    for (int n=0; n<5; ++n){
        std::vector<MolTemplate> types(2);
        std::vector<Molecule> points(2);
        std::vector<Complex> groups(2);
        ForwardRxn rxn;
        auto& angles = rxn.assocAngles;
        angles.theta1 = n==4 ? M_PI : 2.3;
        angles.theta2 = n==4 ? M_PI : 1.9;
        angles.omega = n==4 ? 0. : -0.4;
        angles.phi1 = n>=3 ? NAN : 0.35;
        angles.phi2 = n==4 ? NAN : -0.7;
        for (int i=0; i<2; ++i){
            auto& p=points[i];
            p.molTypeIndex=p.index=i;
            p.tmpComCoord=i==0 ? Coord(1.,2.,3.) : Coord(4.,3.,5.);
            auto& sites=types[i].interfaceList;
            sites.emplace_back("a",i==0 ? Coord(1.,0.,0.) : Coord(0.,1.,0.));
            sites.emplace_back("b",i==0 ? Coord(0.,1.,0.) : Coord(1.,0.,0.));
            p.interfaceList.resize(2);
            for(auto& site: sites) p.tmpICoords.push_back(p.tmpComCoord+site.iCoord);
            auto& body=groups[i];
            body.memberList={i};
            double dr = n==2 ? 0. : (i==0 || n==1 ? 1. : 2.);
            double d=i==0 ? 5. : 3.;
            body.Dr=Coord(dr,dr,dr);
            body.D=Coord(d,d,d);
        }
        auto &p=points[0], &q=points[1];
        auto &a=p.tmpICoords[0], &b=q.tmpICoords[0];
        auto &u=groups[0], &v=groups[1];
        emit(points);
        theta_rotation(a,b,p,q,angles.theta1,u,v,points);
        emit(points);
        theta_rotation(b,a,q,p,angles.theta2,v,u,points);
        emit(points);
        omega_rotation(a,b,0,p,q,u,v,angles.omega,rxn,points,types);
        emit(points);
        if(n<3) phi_rotation(a,b,0,p,q,u,v,rxn.norm1,angles.phi1,rxn,points,types);
        emit(points);
        if(n!=4) phi_rotation(b,a,0,q,p,v,u,rxn.norm2,angles.phi2,rxn,points,types);
        emit(points);
    }
}

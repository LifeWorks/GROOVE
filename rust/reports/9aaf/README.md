# Independent implicit captures

At `30f14fab` the compilation of independent soluble-to-lipid channels uses each template's diffusion, rotation and anchor leg. The shared box has one finite carrier population. Soluble joins and joint spherical motion retain the geometry checks for equal nonrotating rods.

[369979](369979.log.txt) compared all five paths with [369914](../9aae/README.md) on the original two-channel model. The 50 count vectors, 49 position frames and 45 subsequent generator states in the [comparison](surface.tsv) agree. A and B both capture in the first update and leave 11,898 free lipids. Their separate centers and interface heights agree at six printed decimals. This trajectory has no release. The original rates are retained.

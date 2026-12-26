# Surface replay time indexing

PBS 369574 stops at the initial time index check. The lipid model samples every 0.2 µs, the other inputs every 0.1 µs. The driver used a fixed time scale inherited from the axial controls. No solver verdict. #506 uses each declared step and preserves the original precision and duplicate checks. See [369595](../9zw/README.md).

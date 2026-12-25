# Add the first membrane type in a fixed box

Change `71b57887` allows a fixed soluble point model in a box to
acquire its first lower-face partner through a restart addition.
The existing planar template and reaction rules apply. Fiber,
spherical and turnover parents retain their restrictions.

PBS 359726, 359739 and 359745 passed the spatial, serial and
functional suites with 69, 941 and 820 checks respectively, with
overlap. [9tz](../9tz/protocol.md) exercises the new path with two
later rates and different writers.

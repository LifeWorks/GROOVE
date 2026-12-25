# The first state as a product

Solver `b67fa0f2` accepts an explicit plane conversion into
the first state of the molecule template. A point can now pass
through that state or end there. Follow the predecessor chain
from every product including index zero. Check cycles even when
the molecule list explicitly populates a member of the cycle.

[348412](348412.log.txt) passed 41 directed controls. They include
a single catalyst, a pause before its second conversion, native
and serial resumes at the intermediate and final states and a
closed path that must fail. [348414](ci/348414.log.txt) and
[348416](ci/348416.log.txt) passed 880 serial and 768 functional
tests with overlap. [9oq](../9oq/README.md) uses two catalysts
and a fixed mixed initial population with six declaration orders.

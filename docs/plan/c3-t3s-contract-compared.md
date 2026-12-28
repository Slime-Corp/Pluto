# C3 T3's contract compared

**Goal.** An update of T3 changes nothing in what Pluto shows without someone having seen it.

**Shape.** The types stay written by hand, tolerant, and in the core alone: today the screens read JSON by name in some
2,500 places. A script lists T3's contract (methods, streams, fields, their kinds) and keeps the list in the
repository. At each update it prints the differences, and each one is answered: taken, or left out with its reason. A
test decodes samples drawn from T3's own schemas.

An item that the core does not know is kept and shown as unknown, instead of being dropped.

**Refused.** Types generated from T3's schemas: the generator gives empty types for the main streams and loses the
defaults, and the faults met at v0.1.17 were faults of meaning, which decoded well.

**Done when** no file outside the core reads the server's JSON by name; every method that the client calls has a sample
decoded in the tests; a difference left unanswered fails the check; an invented item shows in both clients.

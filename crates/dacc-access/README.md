# dacc-access

The access layer of DACC: it exports the compiled registry to JSON (the whole graph
for tools) and XML (a slice for one question, for agent context).

The serializers write the string by hand, with no external dependencies. The
projection comes from the compiler-checked constants, not from parsing the sources
again.

License — [Apache-2.0](https://github.com/anishukserg/dacc/blob/master/LICENSE).

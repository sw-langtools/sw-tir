# sw-tir

Target-Independent Representation: the SSA IR that frontends emit and
codegens consume.

## Role

Defines:

- `Module`, `Function`, `Block`, `Op`, `Terminator`, `Type`, `Local`,
  `Global`, `FnSig`, `Linkage`, `ICmp`, `ValueId`, `BlockId`, `StructId`,
  `Symbol`.
- `IRBuilder` -- supports both alloca-based naive emission and direct-SSA
  emission per `gen-isa/docs/decisions.md` D3.
- `Module::to_text()` -- placeholder pretty-printer.
- `parse_module()` -- stub for the text-format parser.

SSA with block parameters (decisions.md D2). No `sw-isa-core` or
`sw-target-core` dep -- TIR is innocent of ISA specifics. ISA-specific
operations route through `Op::Intrinsic` and are lowered per-target by
the codegen backend.

## Status

`0.1.0` skeleton. Trait surface from
[`gen-isa/docs/design.md`](https://github.com/sw-vibe-coding/gen-isa/blob/main/docs/design.md)
Sec 4. Pretty-printer and parser are placeholders; the real
implementations land alongside the IBM 1130 codegen in a later saga step.

## Sibling layout

`~/github/sw-langtools/`. See
[`sw-isa-core`](https://github.com/sw-langtools/sw-isa-core) for the full
layout.

## License

MIT.

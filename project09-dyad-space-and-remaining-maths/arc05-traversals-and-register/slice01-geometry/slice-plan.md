# Slice01 · Stack selection, inversion and register placement

[Arc](../arc-plan.md) · [Assignment](cc-prompt.md) · [Ledger](ledger.md)

Preserve every musical choice and error while moving general calculations for both families of stacks, the physical inversion cycles and register placement to the provider.

C3 G3 D4 A4 moves to D3 A3 G4 C5 in one successor step. All four notes still project to the same unordered set. Four successor steps give the original pitches an octave higher, if the register permits. A four-member inversion cycle includes the start and requires only three steps. Do not reject a valid cycle just because the next octave is out of range.

Preserve four distinct layers. An ordered physical tuple retains voice identity. Projection retains its order and multiplicity. An unordered set forgets both. A stack is an admissible traversal, with an independent first choice in each family. The selected quartal form differs from the reverse of the selected quintal form on 13 sets. Uniform period translation retains spacing, while shifting one voice by a period generally changes it. A voice crossing a bound must be reported in original order, after cyclic validation. No inference about perception or general gauge transport is needed.

Compare exact old and new transcripts, including first failures, both dual policies, harmonisation and projected positions. Reuse the earlier exhaustive stack-check.rs and all-voices.rs clients. Exercise Four Returns against the actual pinned pair. Bounded graph checks must verify the full ordered answer, not merely path existence. Root reconciles the matrix and integration after CC proposes results and CDC independently reviews them.

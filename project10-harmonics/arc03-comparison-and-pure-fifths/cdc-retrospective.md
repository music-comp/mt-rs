# Arc03 retrospective · Comparison and pure fifths

The arc answered a musical question that a nearest-note check alone could miss. Both 27/16 and 27/8 give a pitch called A, with the same deviation in cents. Only the latter completes the rising stack. Checking the octave, printed ratio and actual Hz together made the demonstration testable.

Luna built the wrapper and examples. Sol reviewed the public model, verified the package path and asked for the musical reasoning alongside the commands. The coordinator kept the independent numerical witness separate from the example. A fresh reviewer then exercised the packaged code and installed command as a pair.

The workspace coverage report exposed an uneven distribution. The workspace passed 90%, while the new wrapper measured 75.51% on its own. A [separate error check](slice01-comparison/artifacts/error-context.rs) verified the two display variants, their causes and a comparison that fails partway through a series. It does not contribute to the reported percentage. A future maintenance pass can put these assertions into the ordinary integration suite.

Retain the printed-output checks and run the guide from a clean checkout during MA13. A correct local path can mask a stale dependency elsewhere. Keep provider-first delivery and eventual registry checks separate from the current staged result.

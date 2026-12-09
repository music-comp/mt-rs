"""Independent public consumers; no original doer fixture/log is modified."""
import json
import re
from run_native import HERE, SOURCE, TARGET, run, sha, source_check

CONSUMER = HERE/'public-consumer'
MANIFEST = str(CONSUMER/'Cargo.toml')
positive = CONSUMER/'fixtures/positive.rs'
negative = CONSUMER/'fixtures/negative.rs'
active = CONSUMER/'src/main.rs'
assert active.read_bytes() == positive.read_bytes()

readme = run('consumer-01-readme',
             ['cargo','test','--manifest-path',MANIFEST,'--doc','--offline'],
             CONSUMER,{'actual_readme_sha256':sha(SOURCE/'README.md'),
                       'library_doc_source':(CONSUMER/'src/lib.rs').read_text()})
assert readme['exit_code'] == 0
assert any('13 passed; 0 failed; 0 ignored' in r for r in readme['harness_results'])

assert active.read_bytes() == positive.read_bytes()
good = run('consumer-02-public-positive',
           ['cargo','run','--manifest-path',MANIFEST,'--offline'],CONSUMER,
           {'active_fixture':str(active),'active_fixture_sha256':sha(active),
            'preserved_fixture':str(positive),'fixture_validation':'Actual bytes equal inspected positive fixture immediately before invocation.'})
assert good['exit_code'] == 0

active.write_bytes(negative.read_bytes())
assert active.read_bytes() == negative.read_bytes()
bad = run('consumer-03-privacy-negative',
          ['cargo','check','--manifest-path',MANIFEST,'--offline'],CONSUMER,
          {'active_fixture':str(active),'active_fixture_sha256':sha(active),
           'preserved_fixture':str(negative),'expected_exit':101,
           'fixture_validation':'Actual bytes equal inspected private-field negative fixture immediately before invocation; positive already compiled and ran.'})
assert bad['exit_code'] == 101
diagnostics = (HERE/'consumer-03-privacy-negative.stderr.log').read_text()
assert re.findall(r'^error\[(E\d+)\]',diagnostics,re.M) == ['E0616']*3
assert 'field `root`' in diagnostics and 'field `intervals`' in diagnostics
active.write_bytes(positive.read_bytes())

normal_scale = b'Notes:\n  1: C\n  2: D\n  3: E\n  4: F\n  5: G\n  6: A\n  7: B\n  8: C\n'
normal_chord = b'Notes:\n  1: C\n  2: E\n  3: G\n'
for profile in ['debug','release']:
    binary = __import__('pathlib').Path(TARGET)/profile/'mt'
    assert binary.is_file()
    for kind,word,normal in [('scale','Ionian',normal_scale),('chord','Major',normal_chord)]:
        name=f'consumer-cli-{profile}-{kind}-normal'
        result=run(name,[str(binary),kind,'C',word],SOURCE,{'binary_sha256':sha(binary)})
        assert result['exit_code']==0
        assert (HERE/(name+'.stdout.log')).read_bytes()==normal
        assert (HERE/(name+'.stderr.log')).read_bytes()==b''
        name=f'consumer-cli-{profile}-{kind}-128-flat'
        result=run(name,[str(binary),kind,'C'+'b'*128,word],SOURCE,
                   {'binary_sha256':sha(binary),'flat_count':128,'expected_exit':1})
        assert result['exit_code']==1
        assert (HERE/(name+'.stdout.log')).read_bytes()==b''
        err=(HERE/(name+'.stderr.log')).read_text()
        assert 'error:' in err and 'cannot represent absolute semitone' in err

source_check()
print(json.dumps({'independent_consumers':'all passed, including expected privacy rejection',
                  'whole_README_doctests':13,'privacy_error_codes':['E0616']*3,
                  'CLI_processes':8,'source_unchanged':True}),flush=True)

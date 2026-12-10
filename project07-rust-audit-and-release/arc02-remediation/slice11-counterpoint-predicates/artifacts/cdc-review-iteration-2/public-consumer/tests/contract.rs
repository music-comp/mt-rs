use music_comp_mt::counterpoint::{check_first_species, CounterpointError, CounterpointResult};
use music_comp_mt::note::{Note, NoteLetter, Pitch};
use std::error::Error;
fn notes(values: &serde_json::Value) -> Vec<Note> {
    values.as_array().unwrap().iter().map(|v| {
        let letter = match v["letter"].as_str().unwrap() { "C" => NoteLetter::C, "D" => NoteLetter::D, "E" => NoteLetter::E, "F" => NoteLetter::F, "G" => NoteLetter::G, "A" => NoteLetter::A, "B" => NoteLetter::B, _ => panic!("invalid literal") };
        Note::new(Pitch::new(letter, i8::try_from(v["accidental"].as_i64().unwrap()).unwrap()), u8::try_from(v["octave"].as_u64().unwrap()).unwrap())
    }).collect()
}
#[test]
fn all_52_independent_literal_public_reports() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let cases = cases.as_array().unwrap(); assert_eq!(cases.len(), 52);
    for case in cases {
        let cf = notes(&case["cf_notes"]); let cp = notes(&case["cp_notes"]);
        let cf_before = cf.clone(); let cp_before = cp.clone();
        let report = check_first_species(&cf, &cp).unwrap();
        let actual: Vec<_> = report.violations.iter().map(|v| serde_json::json!([v.position, v.rule])).collect();
        assert_eq!(serde_json::Value::Array(actual), case["expected"], "{}", case["label"]);
        assert_eq!(report.valid, report.violations.is_empty());
        assert!(report.violations.iter().all(|v| !v.description.trim().is_empty()));
        assert_eq!(cf, cf_before); assert_eq!(cp, cp_before);
        println!("LITERAL_OK {}", case["label"]);
    }
}
#[test]
fn all_shape_fields_standard_error_and_real_boxed_failure() {
    fn traits<T: Error + Clone + std::fmt::Debug + Eq + Send + Sync + 'static>() {} traits::<CounterpointError>();
    fn composed(cf: &[Note], cp: &[Note]) -> Result<CounterpointResult, Box<dyn Error + Send + Sync>> { Ok(check_first_species(cf, cp)?) }
    let note = Note::new(Pitch::new(NoteLetter::C, 0), 4);
    for (a,b) in [(0,1),(1,0),(300,299),(299,300),(0,300),(300,0)] {
        let cf = vec![note.clone();a]; let cp = vec![note.clone();b]; let before=(cf.clone(),cp.clone());
        let error = check_first_species(&cf,&cp).unwrap_err();
        assert_eq!(error, CounterpointError::LengthMismatch { cantus_firmus:a,counterpoint:b });
        match &error { CounterpointError::LengthMismatch {cantus_firmus,counterpoint} => {assert_eq!((*cantus_firmus,*counterpoint),(a,b));}, _ => panic!("unexpected future error") }
        assert_eq!(error.to_string(), format!("counterpoint length mismatch: cantus firmus has {a} notes, counterpoint has {b} notes"));
        assert!(error.source().is_none()); assert_eq!(error.clone(),error); assert!(format!("{error:?}").contains("LengthMismatch"));
        assert_eq!((cf,cp),before);
    }
    assert!(composed(&[],&[]).unwrap().valid);
    let boxed = composed(&[note],&[]).unwrap_err();
    assert_eq!(boxed.downcast_ref::<CounterpointError>(),Some(&CounterpointError::LengthMismatch{cantus_firmus:1,counterpoint:0}));
}
#[cfg(feature="serde")]
#[test]
fn passive_wire_remains_editable_not_a_validation_certificate() {
    use music_comp_mt::counterpoint::Violation;
    let v=Violation{position:2,rule:"closing".into(),description:"example".into()};
    assert_eq!(serde_json::to_value(&v).unwrap(),serde_json::json!({"position":2,"rule":"closing","description":"example"}));
    let r=CounterpointResult{valid:false,violations:vec![v]};
    assert_eq!(serde_json::to_value(&r).unwrap(),serde_json::json!({"valid":false,"violations":[{"position":2,"rule":"closing","description":"example"}]}));
    let mut external:CounterpointResult=serde_json::from_value(serde_json::json!({"valid":true,"violations":[{"position":999,"rule":"future-rule","description":"external"}]})).unwrap();
    assert!(external.valid);external.violations[0].position=1000;external.valid=false;assert_eq!(external.violations[0].position,1000);
    let false_empty:CounterpointResult=serde_json::from_value(serde_json::json!({"valid":false,"violations":[]})).unwrap();assert!(!false_empty.valid && false_empty.violations.is_empty());
    for (cf,cp) in [(vec![],vec![]),(vec![Note::new(Pitch::new(NoteLetter::C,0),4)],vec![Note::new(Pitch::new(NoteLetter::D,-1),4)])] {
        let report=check_first_species(&cf,&cp).unwrap();assert_eq!(serde_json::from_str::<CounterpointResult>(&serde_json::to_string(&report).unwrap()).unwrap(),report);
    }
}

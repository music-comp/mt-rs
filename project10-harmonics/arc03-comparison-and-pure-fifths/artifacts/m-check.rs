//! Independent paired composition review: public model, full JSON v1 and installed CLI.
include!("../../d-oracle.rs");
use music_comp_mt::acoustics::{HarmonicAnalysis, HarmonicOptions};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path, process::{Command, Stdio}};

fn keys(v: &Value, expected: &[&str]) {
    assert_eq!(v.as_object().unwrap().keys().map(String::as_str).collect::<BTreeSet<_>>(),expected.iter().copied().collect::<BTreeSet<_>>(),"unexpected schema: {v}");
}
fn num(v:&Value)->f64 {v.as_f64().expect("numeric field")}
fn gcd(mut a:u64,mut b:u64)->u64 {while b!=0 {(a,b)=(b,a%b)} a}
fn spelling(coordinate:i64)->(&'static str,i64) {
    (["C","C♯","D","D♯","E","F","F♯","G","G♯","A","A♯","B"][coordinate.rem_euclid(12) as usize],coordinate.div_euclid(12)-1)
}
fn cents_text(x:f64)->String { if x.abs()<0.005 {"0.00".into()} else {format!("{x:+.2}")} }
fn check_json(v:&Value, fundamental:Option<(&str,i32)>,hz:f64,reference:f64,n:u32,forced:bool) {
    let midi=reference==440.0 || forced;
    keys(v,&["metadata","series"]);
    let md=&v["metadata"];
    keys(md,&["schema_version","fundamental","tuning","max_partial","midi_included"]);
    assert_eq!(md["schema_version"],1);
    assert_eq!(md["max_partial"],n);
    assert_eq!(md["midi_included"],midi);
    let f=&md["fundamental"];
    if let Some((name,octave))=fundamental {
        keys(f,&["name","octave","frequency_hz"]);
        assert_eq!(f["name"],name);
        assert_eq!(f["octave"],octave);
    } else { keys(f,&["frequency_hz"]); }
    close(num(&f["frequency_hz"]),hz,1e-12,0.0);
    let t=&md["tuning"];
    keys(t,&["reference_note","reference_frequency_hz","temperament"]);
    assert_eq!(t["reference_note"],"A4");
    assert_eq!(t["reference_frequency_hz"],reference);
    assert_eq!(t["temperament"],"12-edo");
    let rows=v["series"].as_array().unwrap();
    assert_eq!(rows.len(),n as usize);
    for (i,row) in rows.iter().enumerate() {
        let partial=(i+1) as u64;
        if midi {keys(row,&["partial","frequency_hz","reduced_ratio","note","midi","deviation_cents"])}
        else {keys(row,&["partial","frequency_hz","reduced_ratio","note","deviation_cents"])}
        assert_eq!(row["partial"],partial);
        let frequency=hz*partial as f64;
        close(num(&row["frequency_hz"]),frequency,1e-12,0.0);
        let divisor=1_u64<<partial.ilog2();
        let common=gcd(partial,divisor);
        keys(&row["reduced_ratio"],&["numerator","denominator"]);
        assert_eq!(row["reduced_ratio"]["numerator"],partial/common);
        assert_eq!(row["reduced_ratio"]["denominator"],divisor/common);
        let (j,selected,error)=nearest_bounded(reference,2.0,12,frequency,-300,300);
        let (name,octave)=spelling(j+69);
        let note=&row["note"];
        keys(note,&["name","octave","frequency_hz"]);
        assert_eq!(note["name"],name,"partial {partial}, f={frequency}");
        assert_eq!(note["octave"],octave);
        close(num(&note["frequency_hz"]),selected,1e-12,0.0);
        close(num(&row["deviation_cents"]),1200.0*error,0.0,1e-8);
        if midi {
            let (m,_,e)=nearest_bounded(440.0,2.0,12,frequency,-300,300);
            let coordinate=m+69;
            if (0..=127).contains(&coordinate) {
                let object=&row["midi"];
                keys(object,&["number","name","deviation_cents"]);
                let (name,octave)=spelling(coordinate);
                assert_eq!(object["number"],coordinate);
                assert_eq!(object["name"],format!("{name}{octave}"));
                close(num(&object["deviation_cents"]),e*1200.0,0.0,1e-8);
            } else {assert!(row["midi"].is_null());}
        }
    }
}

fn cli(binary:&Path,args:&[String])->std::process::Output {
    Command::new(binary).args(args).output().unwrap()
}
fn check_renderers(binary:&Path,args:&[String],v:&Value) {
    for format in ["table","md"] {
        let mut command=args.to_vec();
        command.extend(["--format".into(),format.into()]);
        let out=cli(binary,&command);
        assert!(out.status.success(),"{:?}: {}",command,String::from_utf8_lossy(&out.stderr));
        assert!(out.stderr.is_empty());
        let text=String::from_utf8(out.stdout).unwrap();
        assert!(!text.contains("-0.00"));
        let lines:Vec<_>=text.lines().collect();
        let enabled=v["metadata"]["midi_included"].as_bool().unwrap();
        let expected_header=if enabled {vec!["Partial","Frequency","(Hz)","Note","MIDI","Cents"]}else{vec!["Partial","Frequency","(Hz)","Note","Cents"]};
        if format=="table" {assert_eq!(lines[0].split_whitespace().collect::<Vec<_>>(),expected_header);}
        else {
            assert_eq!(lines[0],if enabled {"| Partial | Frequency (Hz) | Note | MIDI | Cents |"}else{"| Partial | Frequency (Hz) | Note | Cents |"});
            assert_eq!(lines[1],if enabled {"| ---: | ---: | :--- | :--- | ---: |"}else{"| ---: | ---: | :--- | ---: |"});
        }
        let offset=if format=="table" {1}else{2};
        assert_eq!(lines.len(),v["series"].as_array().unwrap().len()+offset);
        for (row,line) in v["series"].as_array().unwrap().iter().zip(lines.iter().skip(offset)) {
            let actual=if format=="table" {line.split_whitespace().map(str::to_string).collect::<Vec<_>>()}
            else {line.trim().trim_matches('|').split('|').map(|s|s.trim().to_string()).collect::<Vec<_>>()};
            let mut expected=vec![row["partial"].to_string(),format!("{:.3}",num(&row["frequency_hz"])),row["note"]["name"].as_str().unwrap().to_string()];
            if enabled {expected.push(row["midi"]["name"].as_str().unwrap_or("—").to_string());}
            expected.push(cents_text(num(&row["deviation_cents"])));
            assert_eq!(actual,expected,"{format} line {line}");
        }
    }
}

fn check_case(binary:&Path,note:Option<(&str,&str,i32,i64)>,raw:f64,reference:f64,n:u32,forced:bool) {
    let options=HarmonicOptions {max_partial:n,reference_pitch:reference,with_midi:forced};
    let (model,hz,metadata)=if let Some((input,name,octave,coordinate))=note {
        (HarmonicAnalysis::from_note(input,options).unwrap(),reference*2.0_f64.powf((coordinate-69) as f64/12.0),Some((name,octave)))
    } else {(HarmonicAnalysis::from_frequency(raw,options).unwrap(),raw,None)};
    let value=serde_json::to_value(&model).unwrap();
    check_json(&value,metadata,hz,reference,n,forced);
    let mut args=vec!["harmonics".into()];
    if let Some((input,_,_,_))=note {args.push(input.into());} else {args.extend(["--frequency".into(),raw.to_string()]);}
    args.extend(["--max-partial".into(),n.to_string(),"--reference-pitch".into(),reference.to_string()]);
    if forced {args.push("--with-midi".into());}
    let mut json_args=args.clone();
    json_args.extend(["--format".into(),"json".into()]);
    let out=cli(binary,&json_args);
    assert!(out.status.success(),"{json_args:?}: {}",String::from_utf8_lossy(&out.stderr));
    assert!(out.stderr.is_empty());
    let actual:Value=serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(actual,value,"CLI differs from complete public library result: {json_args:?}");
    check_json(&actual,metadata,hz,reference,n,forced);
    if n<=32 {check_renderers(binary,&args,&actual);}
}

fn main() {
    let binary=std::path::PathBuf::from(std::env::args().nth(1).expect("installed mt path"));
    let notes=[("A2","A",2,45),("C2","C",2,36),("A4","A",4,69),("B#3","B#",3,60),("Cb4","Cb",4,59),("C♭4","C♭",4,59),("Bb3","Bb",3,58),("B♭3","B♭",3,58),("F♯3","F♯",3,54),("C-1","C",-1,0),("Cb-1","Cb",-1,-1),("C-2","C",-2,-12),("G9","G",9,127),("G#9","G#",9,128)];
    for note in notes {check_case(&binary,Some(note),0.0,440.0,16,false);}
    for reference in [415.0,432.0,440.0] {
        for forced in [false,true] {
            for note in [("A2","A",2,45),("A3","A",3,57),("A4","A",4,69)] {check_case(&binary,Some(note),0.0,reference,13,forced);}
            for hz in [110.0,256.0,415.0,1.0,20_000.0] {check_case(&binary,None,hz,reference,13,forced);}
        }
    }
    check_case(&binary,Some(("A2","A",2,45)),0.0,440.0,1,false);
    for midi in 0..=127_i64 {
        let f=440.0*2.0_f64.powf((midi-69) as f64/12.0);
        check_case(&binary,None,f,440.0,1,false);
    }
    // Cross both MIDI range boundaries after the unbounded nearest choice.
    for coordinate in [-1.0,-0.51,-0.49,127.49,127.51,128.0] {
        let hz=440.0*2.0_f64.powf((coordinate-69.0)/12.0);
        check_case(&binary,None,hz,440.0,1,false);
    }
    for malformed in [vec!["harmonics"],vec!["harmonics","C"],vec!["harmonics","H2"],vec!["harmonics","A2junk"],vec!["harmonics","A2","--frequency","110"],vec!["harmonics","--frequency","0"],vec!["harmonics","--frequency","NaN"],vec!["harmonics","--frequency","inf"],vec!["harmonics","A2","--reference-pitch","0"],vec!["harmonics","A2","--reference-pitch","NaN"],vec!["harmonics","A2","--max-partial","0"],vec!["harmonics","A2","--max-partial","65537"],vec!["harmonics","A2","--temperament","19-edo"],vec!["harmonics","A2","--format","xml"],vec!["harmonics","--frequency","1.7976931348623157e308","--max-partial","2"],vec!["harmonics","C999999999999999999999999999999"]] {
        let args=malformed.iter().map(|s|s.to_string()).collect::<Vec<_>>();
        let output=cli(&binary,&args);
        assert!(!output.status.success(),"unexpected success {args:?}");
        assert!(output.stdout.is_empty(),"partial stdout {args:?}");
        assert!(!output.stderr.is_empty(),"missing diagnostic {args:?}");
    }
    let default=cli(&binary,&["harmonics".into(),"A2".into(),"--format".into(),"json".into()]);
    assert!(default.status.success());
    let default:Value=serde_json::from_slice(&default.stdout).unwrap();
    check_json(&default,Some(("A",2)),110.0,440.0,16,false);
    let maximum=cli(&binary,&["harmonics".into(),"--frequency".into(),"1".into(),"--max-partial".into(),"65536".into(),"--format".into(),"json".into()]);
    assert!(maximum.status.success());
    assert!(maximum.stderr.is_empty());
    let maximum:Value=serde_json::from_slice(&maximum.stdout).unwrap();
    let rows=maximum["series"].as_array().unwrap();
    assert_eq!(rows.len(),65_536);
    for (i,row) in rows.iter().enumerate() {
        assert_eq!(row["partial"],i+1);
        assert_eq!(num(&row["frequency_hz"]),(i+1) as f64);
    }
    assert_eq!(rows[65_535]["reduced_ratio"]["numerator"],1);
    assert_eq!(rows[65_535]["reduced_ratio"]["denominator"],1);
    // Closed reader exercises the installed executable's established broken-pipe convention.
    let mut child=Command::new(&binary).args(["harmonics","A2","--max-partial","65536"]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    drop(child.stdout.take());
    let output=child.wait_with_output().unwrap();
    assert!(output.status.success(),"broken pipe convention: {}",String::from_utf8_lossy(&output.stderr));
    println!("pair02 M2 complete JSON/model and installed table/Markdown checks passed: named/raw, 415/432/440, 128 MIDI round trips, signed registers, boundaries, malformed inputs and broken pipe");
}

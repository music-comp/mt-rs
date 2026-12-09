use music_comp_mt::{quintal::*, scale::ScaleType};
use serde_json::{json,Value};
use std::error::Error;
fn main() {
 for (raw,expected) in [([0,0,2,7],QuintalError::DuplicatePitchClasses),([0,2,7,255],QuintalError::PitchClassOutOfRange(255))] {
  let err=parent_scales(&raw).unwrap_err(); assert_eq!(err,ParentScaleError::InvalidTarget(expected.clone()));
  assert_eq!(err.source().unwrap().downcast_ref::<QuintalError>(),Some(&expected));
 }
 assert_eq!(ParentScale::new(ScaleType::PentatonicMajor,0,vec![]),Err(ParentScaleError::WrongCardinality{expected:5,actual:0}));
 let standalone=ParentScale::new(ScaleType::PentatonicMajor,1,vec![1,3,5,8,10]).unwrap();
 let summit=serde_json::to_value(orbit_modes(&Orbit::Q777)).unwrap();
 let mut v=summit.clone();v["parent_scales"]=json!([standalone]);assert!(serde_json::from_value::<OrbitModes>(v).is_err());
 for (kind,pcs,num,den) in [(ScaleType::PentatonicMajor,vec![0,2,4,7,9],8,10),(ScaleType::Octatonic,vec![0,1,3,4,6,7,9,10],1,2),(ScaleType::Chromatic,(0..12).collect(),1,3)] {
  let mut v=serde_json::to_value(ParentScale::new(kind,0,pcs).unwrap()).unwrap();v["coverage_num"]=json!(num);v["coverage_den"]=json!(den);assert!(serde_json::from_value::<ParentScale>(v).is_err());
 }
 let mode=serde_json::to_value(OthMode::new(Orbit::Q777,0).unwrap()).unwrap();
 for key in ["steps","pcs_from_c"] {for len in [3,5] {let mut v=mode.clone();v[key]=json!(vec![0;len]);assert!(serde_json::from_value::<OthMode>(v).is_err());}}
 let collisions=[(Orbit::Q777,Orbit::Q877,[2,2,3,5]),(Orbit::Q787,Orbit::Q786,[2,3,3,4]),(Orbit::Q686,Orbit::Q688,[2,2,4,4]),(Orbit::Q878,Orbit::Q876,[1,3,3,5])];
 for (a,b,steps) in collisions {let aa=orbit_modes(&a);let bb=orbit_modes(&b);assert_eq!(aa.step_size_multiset(),steps);assert_eq!(bb.step_size_multiset(),steps);let mut v=serde_json::to_value(aa).unwrap();v["modes"]=serde_json::to_value(bb.modes()).unwrap();assert!(serde_json::from_value::<OrbitModes>(v).is_err());}
 let mut sub=summit.clone();sub["parent_scales"]=json!([ParentScale::new(ScaleType::PentatonicMajor,5,vec![0,2,5,7,9]).unwrap(),ParentScale::new(ScaleType::PentatonicMajor,0,vec![0,2,4,7,9]).unwrap()]);let decoded:OrbitModes=serde_json::from_value(sub).unwrap();assert_eq!(decoded.parent_scales().iter().map(ParentScale::root).collect::<Vec<_>>(),[0,5]);
 let mut sub=serde_json::to_value(orbit_modes(&Orbit::Q686)).unwrap();sub["parent_scales"]=json!([ParentScale::new(ScaleType::WholeTone,2,vec![0,2,4,6,8,10]).unwrap(),ParentScale::new(ScaleType::WholeTone,0,vec![0,2,4,6,8,10]).unwrap()]);let decoded:OrbitModes=serde_json::from_value(sub).unwrap();assert_eq!(decoded.parent_scales().iter().map(ParentScale::root).collect::<Vec<_>>(),[0,2]);
 let graph=serde_json::to_value(BaseSpace::new()).unwrap();
 let mut bad=graph.clone();bad["chords"][0]=json!({"pcs":[0,1,2,3]});assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
 let mut bad=graph.clone();bad["adjacency"].as_array_mut().unwrap().pop();assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
 let mut bad=graph.clone();bad["adjacency"].as_array_mut().unwrap().push(json!([]));assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
 for field in ["chords","adjacency"] {let mut bad=graph.clone();bad[field]=json!([]);assert!(serde_json::from_value::<BaseSpace>(bad).is_err());}
 assert!(serde_json::from_value::<BaseSpace>(json!({"chords":[],"adjacency":[]})).is_err());
 let mut bad=graph.clone();bad["chords"].as_array_mut().unwrap().swap(0,1);bad["adjacency"].as_array_mut().unwrap().swap(0,1);
 for row in bad["adjacency"].as_array_mut().unwrap() {for i in row.as_array_mut().unwrap() {match i.as_u64().unwrap(){0=>*i=json!(1),1=>*i=json!(0),_=>{}}}row.as_array_mut().unwrap().sort_by_key(|i|i.as_u64());}
 assert!(serde_json::from_value::<BaseSpace>(bad).is_err());
 macro_rules! strict {($ty:ty,$v:expr,$key:expr)=>{{let value:Value=$v;let raw=serde_json::to_string(&value).unwrap();let key=$key;let injected=format!("{{{}:{},{}",serde_json::to_string(key).unwrap(),serde_json::to_string(&value[key]).unwrap(),&raw[1..]);let error=serde_json::from_str::<$ty>(&injected).unwrap_err();assert!(error.to_string().contains("duplicate field"),"{error}");let mut missing=value.clone();missing.as_object_mut().unwrap().remove(key);assert!(serde_json::from_value::<$ty>(missing).is_err());let mut unknown=value.clone();unknown["__unknown"]=json!(0);assert!(serde_json::from_value::<$ty>(unknown).is_err());let mut typed=value;typed[key]=json!(false);assert!(serde_json::from_value::<$ty>(typed).is_err());}};}
 strict!(OthMode,mode,"orbit");strict!(ParentScale,serde_json::to_value(ParentScale::new(ScaleType::PentatonicMajor,0,vec![0,2,4,7,9]).unwrap()).unwrap(),"root");strict!(OrbitModes,summit,"orbit");strict!(BaseSpace,graph.clone(),"adjacency");
 println!("PUBLIC_BOUNDARIES_OK exact nested source/downcast; valid-root empty; standalone/noncontaining; 3 equivalent ratios; 4 wrong-length arrays; 4 valid other-orbit collision snapshots; 2 normalized parent subsets; nonOTH/missing-row/extra-row/empty/sorted-isomorphic graph; all4 valid-record duplicate/missing/unknown/type controls");
 println!("CANONICAL_GRAPH_JSON={}",serde_json::to_string(&serde_json::from_value::<BaseSpace>(graph).unwrap()).unwrap());
}

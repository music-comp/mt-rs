//! Fresh public-client composition oracle. No provider implementation imports.
use music_comp_mt::acoustics::{AcousticsError,HarmonicSeries,DEFAULT_PARTIALS,MAX_PARTIALS};

fn expected_ratio(number: u32) -> (u64,u64) {
    let mut denominator=1_u64;
    while denominator*2<=u64::from(number) { denominator*=2; }
    let mut numerator=u64::from(number);
    while denominator%2==0 && numerator%2==0 { numerator/=2; denominator/=2; }
    (numerator,denominator)
}
fn verify(base: f64, count: u32) {
    let series=HarmonicSeries::new(base,count).unwrap();
    assert_eq!(series.fundamental_hz().to_bits(),base.to_bits());
    assert_eq!(series.partials().len(),count as usize);
    for (offset,partial) in series.partials().iter().enumerate() {
        let number=u32::try_from(offset+1).unwrap();
        assert_eq!(partial.number(),number);
        assert_eq!(partial.frequency_hz().to_bits(),(base*f64::from(number)).to_bits());
        assert_eq!(partial.reduced_ratio(),expected_ratio(number));
    }
}
fn main() {
    assert_eq!((DEFAULT_PARTIALS,MAX_PARTIALS),(16,65_536));
    let default=HarmonicSeries::with_default(110.0).unwrap();
    assert_eq!(default.partials().len(),16);
    for (index,hz,ratio) in [(1,110.0,(1,1)),(3,330.0,(3,2)),(7,770.0,(7,4)),(16,1760.0,(1,1))] {
        let p=&default.partials()[index-1];
        assert_eq!(p.number(),index as u32);
        assert_eq!(p.frequency_hz(),hz);
        assert_eq!(p.reduced_ratio(),ratio);
    }
    assert_eq!(default.partials()[2].reduced_ratio(),default.partials()[5].reduced_ratio());
    assert_eq!(default.partials()[5].reduced_ratio(),default.partials()[11].reduced_ratio());
    assert_ne!(default.partials()[2].frequency_hz(),default.partials()[5].frequency_hz());
    for base in [110.0,110.125,0.1,f64::MIN_POSITIVE,f64::from_bits(1)] {
        for count in [1,3,16,4096,65_535,65_536] { verify(base,count); }
    }
    verify(f64::MAX,1);
    verify(f64::MAX/65_536.0,65_536);
    for base in [0.0,-0.0,-110.0,f64::NAN,f64::INFINITY,f64::NEG_INFINITY] {
        assert!(HarmonicSeries::new(base,16).is_err());
        assert!(HarmonicSeries::with_default(base).is_err());
    }
    for count in [0,65_537,u32::MAX] { assert!(HarmonicSeries::new(110.0,count).is_err()); }
    assert!(HarmonicSeries::new(f64::MAX,2).is_err());
    assert!(HarmonicSeries::with_default(f64::MAX).is_err());
    let zero=HarmonicSeries::new(110.0,0).unwrap_err();
    let excessive=HarmonicSeries::new(110.0,65_537).unwrap_err();
    let invalid=HarmonicSeries::new(-1.0,16).unwrap_err();
    let overflow=HarmonicSeries::new(f64::MAX,2).unwrap_err();
    assert_eq!(zero,AcousticsError::ZeroPartials);
    assert_eq!(excessive,AcousticsError::TooManyPartials { requested:65_537 });
    assert_eq!(invalid,AcousticsError::InvalidFundamental);
    assert_eq!(overflow,AcousticsError::FrequencyOverflow);
    assert_eq!(HarmonicSeries::new(f64::NAN,0),Err(AcousticsError::InvalidFundamental));
    assert_eq!(HarmonicSeries::new(-1.0,u32::MAX),Err(AcousticsError::InvalidFundamental));
    assert_eq!(HarmonicSeries::new(f64::MAX,0),Err(AcousticsError::ZeroPartials));
    assert_eq!(HarmonicSeries::new(f64::MAX,u32::MAX),Err(AcousticsError::TooManyPartials {requested:u32::MAX}));
    for (i,a) in [&zero,&excessive,&invalid,&overflow].iter().enumerate() {
        assert!(!a.to_string().is_empty());
        let _: &dyn std::error::Error=*a;
        for b in [&zero,&excessive,&invalid,&overflow].iter().skip(i+1) {
            assert_ne!(std::mem::discriminant(*a),std::mem::discriminant(*b));
        }
    }
    println!("independent paired series oracle: all ordered rows through 65536, direct Hz bits, exact octave fractions, preserved registers and typed distinct failures passed");
}

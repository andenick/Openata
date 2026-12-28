//! The listening kit: loudness is matched, files read back, and answers are judged as the report
//! says.

use ct_evaluate::listen::{chance, match_loudness, one_of_each_first, read_wav, verdicts, write_wav};
use ct_test::sine;

#[test]
fn loudness_is_equal_and_nothing_clips() {
    let mut a = (sine(300.0, 0.05, 48_000.0, 2.0), sine(300.0, 0.05, 48_000.0, 2.0));
    let mut b = (sine(2000.0, 0.9, 48_000.0, 2.0), vec![0.0; 96_000]);
    let mut c = (ct_dsp::measure::white_noise(96_000, 0.3, 2), ct_dsp::measure::white_noise(96_000, 0.3, 3));
    let goal = match_loudness(&mut [&mut a, &mut b, &mut c]);
    for s in [&a, &b, &c] {
        let l = ct_analysis::analyse(&s.0, &s.1, 48_000.0);
        let v = ct_analysis::level_while(&s.0, &s.1, 48_000.0, &|| true).unwrap();
        assert!((v.integrated_lufs.unwrap() as f32 - goal).abs() < 0.05, "{:?}", l.rms_dbfs);
        assert!(v.true_peak_dbtp.unwrap() < -0.9);
    }
    let f = std::env::temp_dir().join(format!("ct-evaluate-{}.wav", std::process::id()));
    write_wav(&f, &c).unwrap();
    let back = read_wav(&f).unwrap();
    std::fs::remove_file(&f).unwrap();
    assert_eq!(back.0.len(), 96_000);
    assert!(back.0.iter().zip(&c.0).chain(back.1.iter().zip(&c.1)).all(|(x, y)| (x - y).abs() < 1e-4));
}

#[test]
fn chances_are_those_of_the_report() {
    // 5 of 6 the same by luck with three equal answers 1.8 %; 10 of 12 for one side or the other
    // 3.9 %; 12 of 16 3.8 %.
    assert!((chance(6, 5, 1.0 / 3.0) - 0.0178).abs() < 0.0005);
    assert!((2.0 * chance(12, 10, 0.5) - 0.0386).abs() < 0.0005);
    assert!((chance(16, 12, 0.5) - 0.0384).abs() < 0.0005);
}

fn session(repeat: [&str; 6], pressed: usize, trap: &str) -> String {
    let mut key = String::from("seed 1\nnumber,part,role,A or only,B\n");
    let mut sheet = String::from("number,answer,word\n");
    let mut n = 0;
    for i in 0..12 {
        n += 1;
        key += &format!("{n:02},2,pair,tine/{i} | plain,tine/{i} | pressure\n");
        sheet += &format!("{n:02},{},\n", if i < pressed { 2 } else { 1 });
    }
    for i in 0..20 {
        n += 1;
        key += &format!("{n:02},3,new,wand/{i},\n");
        sheet += &format!("{n:02},{},\"thin, dull\"\n", 1 + i % 3);
    }
    for (i, a) in repeat.iter().enumerate() {
        n += 1;
        key += &format!("{n:02},3,again,wand/{i},\n");
        sheet += &format!("{n:02},{a},\n");
    }
    n += 1;
    key += &format!("{n:02},3,trap: drop,x broken on purpose,\n");
    sheet += &format!("{n:02},{trap},\nremembered,,the bell\n");
    verdicts(&key, &sheet)
}
#[test]
fn a_session_goes_round_all_plugins() {
    let list: Vec<(usize, usize)> = [3, 3, 3, 1, 1, 2, 3, 1].into_iter().enumerate().map(|(k, i)| (i, k)).collect();
    let got: Vec<usize> = one_of_each_first(list).iter().map(|x| x.0).collect();
    assert_eq!(got, [3, 1, 2, 3, 1, 3, 1, 3]);
}
#[test]
fn answers_are_judged() {
    // The first answers to sounds 0 to 5 are 1 2 3 1 2 3.
    let good = session(["1", "2", "3", "1", "2", "1"], 10, "3");
    assert!(good.contains("trusted? Yes"), "{good}");
    assert!(good.contains("same answer: 5 of 6"), "{good}");
    assert!(good.contains("pressure wins"), "{good}");
    assert!(good.contains("thin, dull") && good.contains("the bell"), "{good}");
    assert!(session(["1", "2", "3", "1", "1", "1"], 9, "3").contains("trusted? No"), "four of six is not enough");
    assert!(session(["1", "2", "3", "1", "2", "3"], 9, "3").contains("no verdict"), "nine of twelve can be chance");
    assert!(session(["1", "2", "3", "1", "2", "3"], 10, "1").contains("trusted? No"), "the trap was kept");
}

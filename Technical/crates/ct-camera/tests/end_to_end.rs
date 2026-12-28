//! The finished program from pictures to numbers: started like a user would, read like a plugin
//! and like the Max for Live device would.

use ct_camera::COUNT;
use ct_camera::frame::Frame;
use ct_camera::synth::disc;
use ct_core::camera::{Bus, CHANNELS};
use std::collections::BTreeMap;
use std::net::UdpSocket;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn index(id: &str) -> usize {
    CHANNELS.iter().position(|c| c.0 == id).unwrap()
}

#[test]
fn pictures_reach_the_bus_and_osc() {
    let home = std::env::temp_dir().join(format!("ct-camera-e2e-{}", std::process::id()));
    let folder = home.join("pictures");
    std::fs::create_dir_all(&folder).unwrap();
    // A bright ball that hops up and down on the left of the picture. In the mirror: on the right.
    for k in 0..6 {
        let mut f = Frame::new(320, 240);
        f.rgb.chunks_exact_mut(3).for_each(|p| p.copy_from_slice(&[120, 90, 60]));
        disc(&mut f, 64.0, 60.0 + 3.0 * [0.0, 1.0, 2.0, 3.0, 2.0, 1.0][k], 20.0, [240, 230, 220]);
        image::save_buffer(folder.join(format!("{k}.png")), &f.rgb, 320, 240, image::ColorType::Rgb8).unwrap();
    }
    let listen = UdpSocket::bind("127.0.0.1:0").unwrap();
    listen.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
    let port = listen.local_addr().unwrap().port();
    std::fs::write(home.join("camera.json"), format!(r#"{{"osc": true, "osc_port": {port}, "ranges": {{"light": [0.2, 0.6]}}}}"#)).unwrap();

    let mut program = Command::new(env!("CARGO_BIN_EXE_common-tone-camera"))
        .args(["--headless", "--source"])
        .arg(&folder)
        .env("COMMON_TONE_HOME", &home)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let bus = Bus::open_at(&home.join("camera.bus")).unwrap();
    let begin = Instant::now();
    while (bus.sequence() < 60) && begin.elapsed() < Duration::from_secs(60) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut osc = BTreeMap::new();
    let mut buffer = [0; 128];
    // The socket holds old messages too; the newest of each address counts. Pictures keep coming between
    // two readings, so OSC and bus are compared after every message until both show the same picture.
    let (mut v, mut agree) = ([0.0; COUNT], false);
    let until = Instant::now() + Duration::from_secs(20);
    while !agree && Instant::now() < until {
        let Ok((n, from)) = listen.recv_from(&mut buffer) else { continue };
        assert!(from.ip().is_loopback());
        let Ok((_, rosc::OscPacket::Message(m))) = rosc::decoder::decode_udp(&buffer[..n]) else { panic!("not OSC") };
        osc.insert(m.addr, m.args[0].clone().float().unwrap());
        v = std::array::from_fn(|i| bus.value(i));
        agree = CHANNELS.iter().zip(v).all(|(c, v)| osc.get(&format!("/ct/{}", c.0)).is_some_and(|o| (o - v).abs() < 0.05));
    }
    let live = bus.is_live();
    let _ = program.kill();
    let _ = program.wait();
    std::thread::sleep(Duration::from_millis(700));
    let gone = !bus.is_live();
    println!("bus after {} pictures: {:?}", bus.sequence(), CHANNELS.iter().zip(v).map(|(c, v)| format!("{} {v:.2}", c.0)).collect::<Vec<_>>());

    assert!(live && gone, "live while running, gone after");
    assert_eq!(osc.len(), COUNT, "one address per channel");
    assert!((v[index("motion_side")] - 0.8).abs() < 0.02, "the mirror puts it on the right");
    assert!((v[index("motion_height")] - 0.73).abs() < 0.04);
    assert!(v[index("motion")] > 0.05);
    // Mean grey 0.40 on the learned range 0.2 to 0.6.
    assert!((0.4..0.65).contains(&v[index("light")]), "{}", v[index("light")]);
    assert!(v[index("warmth")] > 0.7);
    for id in ["right_height", "left_open", "spread"] {
        assert_eq!(v[index(id)], 0.0, "no hand, no value");
    }
    assert_eq!(v[index("right_tilt")], 0.5);
    assert!(agree, "OSC and bus never showed the same picture: {osc:?} {v:?}");
    std::fs::remove_dir_all(&home).unwrap();
}

#[test]
fn demonstration_moves_every_hand_channel() {
    let home = std::env::temp_dir().join(format!("ct-camera-demo-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut program = Command::new(env!("CARGO_BIN_EXE_common-tone-camera"))
        .args(["--headless", "--demo", "--seconds", "9"])
        .env("COMMON_TONE_HOME", &home)
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let bus = Bus::open_at(&home.join("camera.bus")).unwrap();
    let mut range = [(1.0f32, 0.0f32); COUNT];
    while program.try_wait().unwrap().is_none() {
        std::thread::sleep(Duration::from_millis(10));
        if bus.sequence() > 15 {
            range.iter_mut().enumerate().for_each(|(i, r)| *r = (r.0.min(bus.value(i)), r.1.max(bus.value(i))));
        }
    }
    for (c, (lo, hi)) in CHANNELS.iter().zip(range).take(13) {
        assert!(hi - lo > 0.1, "{} stays between {lo} and {hi}", c.0);
    }
    std::fs::remove_dir_all(&home).unwrap();
}

#[test]
fn problems_are_told_plainly() {
    let run = |args: &[&str]| {
        let home = std::env::temp_dir().join(format!("ct-camera-err-{}", std::process::id()));
        let o = Command::new(env!("CARGO_BIN_EXE_common-tone-camera")).args(args).env("COMMON_TONE_HOME", home).output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&o.stderr).to_string())
    };
    let (ok, text) = run(&["--headless", "--source", "/no/such/folder"]);
    assert!(!ok && text.contains("there is no"), "{text}");
    let (ok, text) = run(&["--nonsense"]);
    assert!(!ok && text.contains("--help"), "{text}");
    // Only where there is no camera, as on a build server.
    if ct_camera::capture::cameras().is_ok_and(|c| c.is_empty()) {
        let (ok, text) = run(&["--headless"]);
        assert!(!ok && text.contains("There is no camera"), "{text}");
    }
}

use ct_core::{Note, Timed};
use ct_test::*;
use ct_vowel::PLUGIN;
fn dump(n:&str,x:&[f32]){let d=std::env::var("CT_DUMP").unwrap();let b:Vec<u8>=x.iter().flat_map(|v|v.to_le_bytes()).collect();std::fs::write(format!("{d}/{n}.f32"),b).unwrap();}
#[test]
#[ignore]
fn renders(){
    for (n,s) in [("ah",&[("tongue",0.1f32),("mouth",1.0)][..]),("ee",&[("tongue",1.0),("mouth",0.0)]),("oo",&[("tongue",0.0),("mouth",0.0)]),("def",&[])]{
        for key in [41u8,53,65,77,84]{
            let mut rig=Rig::new(&PLUGIN.def,48000.0);
            rig.set(&[("room",0.0)]);rig.set(s);
            if n!="def"{rig.set(&[("singers",1.0),("looseness",0.0),("vibrato",0.0),("breath",0.0),("size",17.5),("size_follow",0.0)]);}
            let y=rig.note(key,0.8,1.5,2.0).0;dump(&format!("{n}{key}"),&y);
            println!("{n}{key} peak {:.1} rms {:.1}",db(peak(&y)),db(rms(&y[24000..60000])));
        }
    }
    for pr in PLUGIN.def.presets{let mut rig=Rig::new(&PLUGIN.def,48000.0);rig.preset(pr.name);
        let z=vec![0.0;96000];
        let mut e=vec![on(0,48,0.8),on(0,55,0.8),on(0,60,0.8),on(0,64,0.8)];
        for k in [48,55,60,64]{e.push(Timed{at:30000,note:Note::Pressure{v:0.7,ch:0,key:Some(k)}});}
        let y=rig.run(&z,&z,None,&e).0;println!("{} chord {:.1} pressed {:.1}",pr.name,db(peak(&y[..30000])),db(peak(&y[30000..])));}
}
/// Pictures while sounding.
pub fn live(p:&'static ct_ui::Plugin,set:&[(&str,f32)],notes:&[Timed],secs:f32,dark:bool,file:&str){
    let mut rig=Rig::new(&p.def,48000.0);rig.set(set);let z=vec![0.0;(secs*48000.0) as usize];rig.run(&z,&z,None,notes);
    let mut h=ct_ui::Headless::new(p,rig.shared.clone(),dark,2.0);for _ in 0..6{h.frame(vec![]);}
    h.save(&std::path::PathBuf::from(std::env::var("CT_DUMP").unwrap()).join(file)).unwrap();
}
#[test]
#[ignore]
fn pics(){
    live(&PLUGIN,&[],&[on(0,50,0.8)],0.6,true,"p1.png");
    live(&PLUGIN,&[("tongue",1.0),("mouth",0.05),("nose",0.5)],&[on(0,57,0.8)],0.6,true,"p2.png");
    live(&PLUGIN,&[("tongue",0.0),("mouth",1.0)],&[on(0,45,0.8)],0.6,false,"p3.png");
    live(&PLUGIN,&[("tongue",0.0),("mouth",0.0)],&[on(0,45,0.8)],0.6,false,"p4.png");
}

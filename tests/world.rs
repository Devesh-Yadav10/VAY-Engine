use glam::Vec2;
use vay_engine::*;
fn empty() -> Scene {
    Scene {
        gravity: 18.,
        bounce: 0.8,
        pegs: vec![],
    }
}
#[test]
fn round_trip() {
    let mut scene = Scene::parse(include_str!("../assets/board.json")).unwrap();
    let n = scene.pegs.len();
    assert!(scene.edit(Vec2::new(4., 2.)));
    assert_eq!(scene.pegs.len(), n - 1);
    assert!(scene.edit(Vec2::new(4., 2.)));
    assert_eq!(
        Scene::parse(&serde_json::to_string(&scene).unwrap()).unwrap(),
        scene
    );
}
#[test]
fn reject_invalid_data() {
    for s in [
        "{}",
        r#"{"gravity":0,"bounce":0.3,"pegs":[]}"#,
        r#"{"gravity":10,"bounce":0.3,"pegs":[[3,4],[3,4]]}"#,
    ] {
        assert!(Scene::parse(s).is_err());
    }
    assert!(!empty().edit(Vec2::ZERO));
}
#[test]
fn exit_cleans_up() {
    let mut w = Simulation::new(&empty());
    w.launch(3., 0.);
    let exits: Vec<_> = (0..140).flat_map(|_| w.advance(DT)).collect();
    assert_eq!(exits, vec![3.]);
    assert_eq!(w.active(), 0);
    assert!(!w.sparks.is_empty());
    for _ in 0..70 {
        w.advance(DT);
    }
    assert!(w.sparks.is_empty());
}
fn position(w: &Simulation) -> Vec2 {
    let mut p = Vec2::ZERO;
    w.draw(|d, m| {
        if m {
            p = d.center
        }
    });
    p
}
#[test]
fn peg_bounces() {
    let mut s = empty();
    s.edit(Vec2::new(8., 3.));
    let mut w = Simulation::new(&s);
    w.launch(8., 0.);
    let mut prev = 0.;
    for _ in 0..100 {
        w.advance(DT);
        let y = position(&w).y;
        if y < prev && w.active() == 1 {
            return;
        }
        prev = y;
    }
    panic!("No bounce");
}
#[test]
fn fixed_step() {
    let mut a = Simulation::new(&empty());
    let mut b = Simulation::new(&empty());
    a.launch(5., 1.);
    b.launch(5., 1.);
    for _ in 0..30 {
        a.advance(DT * 2.);
        b.advance(DT);
        b.advance(DT);
    }
    assert_eq!(position(&a), position(&b));
}
#[test]
fn bounded_input() {
    let mut w = Simulation::new(&empty());
    assert!(!w.launch(f32::NAN, 0.));
    for i in 0..32 {
        assert!(w.launch(i as f32 * 0.5, 0.));
    }
    assert!(!w.launch(4., 0.));
}

#[test]
fn custom_bursts_expire_and_obey_cap() {
    let mut w = Simulation::new(&empty());
    w.burst.count = 64;
    w.burst.life = 0.25;
    for _ in 0..80 {
        w.emit(Vec2::ZERO);
    }
    assert_eq!(w.sparks.len(), 4096);
    w.age_sparks(0.26);
    assert!(w.sparks.is_empty());
}

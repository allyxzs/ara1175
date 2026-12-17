use ara1175::grafico::chart_svg;
use ara1175::json::parse_activities;
use ara1175::nucleo::{analyze, demo_activities, level, load, summary_json, Activity};
use ara1175::web::PAGE;

#[test]
fn demo_balance() {
    let s = analyze(&demo_activities()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.total_minutes, 335.0);
    assert_eq!(s.rest_minutes, 90.0);
    assert_eq!(s.peak_sensory, 9.0);
    assert!(s.items[0].value >= s.items[5].value);
    assert!(s.tips.contains(&"lower_sensory"));
}
#[test]
fn load_and_levels() {
    let a = Activity { name: "x".into(), kind: "focus".into(), minutes: 60.0, energy: 10.0, sensory: 0.0 };
    assert_eq!(load(&a), 6.0);
    assert_eq!(level(80), "balanced"); assert_eq!(level(50), "stretched"); assert_eq!(level(10), "overloaded");
}
#[test]
fn rest_helps() {
    let hard = vec![Activity { name: "a".into(), kind: "social".into(), minutes: 240.0, energy: 9.0, sensory: 9.0 }];
    let mut with_rest = hard.clone();
    with_rest.push(Activity { name: "r".into(), kind: "rest".into(), minutes: 120.0, energy: 1.0, sensory: 1.0 });
    assert!(analyze(&with_rest).unwrap().score > analyze(&hard).unwrap().score);
}
#[test]
fn errors() {
    assert!(analyze(&[]).is_err());
    let bad = vec![Activity { name: "x".into(), kind: "party".into(), minutes: 30.0, energy: 1.0, sensory: 1.0 }];
    assert!(analyze(&bad).is_err());
    assert!(parse_activities("{}").is_err());
}
#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/dia.json").unwrap();
    let acts = parse_activities(&raw).unwrap();
    assert_eq!(acts.len(), 6);
    assert!(summary_json(&analyze(&acts).unwrap()).contains("\"score\":"));
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_activities()), chart_svg(&demo_activities()));
    assert!(chart_svg(&demo_activities()).contains("Deep work"));
}
#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1175-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "spiral"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    for key in ["title", "subtitle", "hero", "items", "analyze", "limits", "balanced"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}
#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "127.0.0.1:11750"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}

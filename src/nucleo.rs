//! Core: energy + sensory load per activity, balance with rest credited.
use crate::json::escape;

#[derive(Debug, Clone)]
pub struct Activity { pub name: String, pub kind: String, pub minutes: f64, pub energy: f64, pub sensory: f64 }
#[derive(Debug, Clone)]
pub struct Item { pub name: String, pub tag: String, pub value: f64, pub detail: String }
#[derive(Debug, Clone)]
pub struct Summary {
    pub count: usize, pub score: i64, pub level: &'static str,
    pub total_minutes: f64, pub rest_minutes: f64, pub peak_sensory: f64,
    pub kpis: Vec<(String, String)>, pub items: Vec<Item>, pub tips: Vec<&'static str>,
}
pub const KINDS: [&str; 5] = ["focus", "social", "errand", "rest", "creative"];

pub fn load(a: &Activity) -> f64 {
    ((a.energy * 0.6 + a.sensory * 0.4) * a.minutes / 60.0 * 100.0).round() / 100.0
}
pub fn level(score: i64) -> &'static str {
    if score >= 65 { "balanced" } else if score >= 40 { "stretched" } else { "overloaded" }
}
pub fn demo_activities() -> Vec<Activity> {
    let mk = |name: &str, kind: &str, minutes: f64, energy: f64, sensory: f64| Activity {
        name: name.into(), kind: kind.into(), minutes, energy, sensory };
    vec![
        mk("Deep work block", "focus", 90.0, 7.0, 3.0),
        mk("Team meeting", "social", 60.0, 6.0, 8.0),
        mk("Supermarket run", "errand", 45.0, 5.0, 9.0),
        mk("Quiet rest", "rest", 60.0, 1.0, 1.0),
        mk("Drawing", "creative", 50.0, 3.0, 2.0),
        mk("Evening walk", "rest", 30.0, 2.0, 3.0),
    ]
}
pub fn analyze(acts: &[Activity]) -> Result<Summary, String> {
    if acts.is_empty() { return Err("no activities".into()); }
    for a in acts {
        if a.name.trim().is_empty() { return Err("activity without name".into()); }
        if !KINDS.contains(&a.kind.as_str()) { return Err(format!("unknown kind {}", a.kind)); }
        if !(1.0..=1440.0).contains(&a.minutes) { return Err("minutes out of range".into()); }
        if !(0.0..=10.0).contains(&a.energy) || !(0.0..=10.0).contains(&a.sensory) {
            return Err("energy/sensory must be 0-10".into());
        }
    }
    let total: f64 = acts.iter().map(|a| a.minutes).sum();
    let rest: f64 = acts.iter().filter(|a| a.kind == "rest").map(|a| a.minutes).sum();
    let peak = acts.iter().map(|a| a.sensory).fold(0.0f64, f64::max);
    let demand: f64 = acts.iter().filter(|a| a.kind != "rest").map(load).sum();
    let mut score = 100.0 - demand * 2.2 + (rest / 30.0) * 4.0;
    if peak >= 8.0 { score -= 6.0; }
    if rest < 30.0 { score -= 8.0; }
    let score = score.round().clamp(0.0, 100.0) as i64;
    let mut items: Vec<Item> = acts.iter().map(|a| Item {
        name: a.name.clone(), tag: a.kind.clone(), value: load(a),
        detail: format!("{:.0} min · E{:.0} S{:.0}", a.minutes, a.energy, a.sensory),
    }).collect();
    items.sort_by(|x, y| y.value.partial_cmp(&x.value).unwrap());
    let mut tips: Vec<&'static str> = Vec::new();
    if score < 65 { tips.push("add_break"); }
    if peak >= 8.0 { tips.push("lower_sensory"); }
    if acts.iter().any(|a| a.kind == "focus" && a.minutes > 90.0) { tips.push("protect_focus"); }
    if tips.is_empty() { tips.push("keep_rhythm"); }
    Ok(Summary {
        count: acts.len(), score, level: level(score), total_minutes: total,
        rest_minutes: rest, peak_sensory: peak,
        kpis: vec![("k_count".into(), acts.len().to_string()),
                   ("k_minutes".into(), format!("{:.0}", total)),
                   ("k_rest".into(), format!("{:.0}", rest))],
        items, tips,
    })
}
pub fn summary_json(s: &Summary) -> String {
    let kpis = s.kpis.iter().map(|(k, v)| format!("{{\"key\":\"{}\",\"value\":\"{}\"}}", k, escape(v)))
        .collect::<Vec<_>>().join(",");
    let items = s.items.iter().map(|i| format!(
        "{{\"name\":\"{}\",\"tag\":\"{}\",\"value\":{:.2},\"detail\":\"{}\"}}",
        escape(&i.name), i.tag, i.value, escape(&i.detail))).collect::<Vec<_>>().join(",");
    let tips = s.tips.iter().map(|t| format!("\"{}\"", t)).collect::<Vec<_>>().join(",");
    format!("{{\"count\":{},\"score\":{},\"level\":\"{}\",\"kpis\":[{}],\"items\":[{}],\"tips\":[{}]}}",
        s.count, s.score, s.level, kpis, items, tips)
}

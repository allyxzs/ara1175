use crate::nucleo::{analyze, Activity};
/// Load bars per activity, deterministic byte-for-byte.
pub fn chart_svg(acts: &[Activity]) -> String {
    let s = analyze(acts).expect("demo activities are valid");
    let max = s.items.iter().map(|i| i.value).fold(1.0f64, f64::max);
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 480\" role=\"img\" aria-label=\"Activity load\">\n");
    out.push_str("<rect width=\"880\" height=\"480\" fill=\"#150e2e\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f3efff\">ARA 1175 — Activity load (energy + sensory)</text>\n");
    for (i, it) in s.items.iter().enumerate() {
        let y = 86 + i * 62; let w = it.value / max * 430.0;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#ddd0ff\">{}</text>", y + 22, it.name));
        out.push_str(&format!("<rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"#a78bfa\"/>", y, w));
        out.push_str(&format!("<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} {}</text>\n", 312.0 + w, y + 22, it.value, it.tag));
    }
    out.push_str("</svg>\n"); out
}

use crate::nucleo::demo;
pub fn grafico() -> String {
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"360\" viewBox=\"0 0 640 360\">");
    out.push_str("<rect width=\"640\" height=\"360\" fill=\"#0a1424\"/><text x=\"30\" y=\"40\" fill=\"#ffffff\" font-size=\"22\" font-family=\"sans-serif\">ARA 2015 · Rehabilitation Robot Planner</text>");
    for (i, r) in demo().items.iter().enumerate() {
        let y = 70 + i * 52;
        let name: String = r.name.chars().take(38).collect();
        out.push_str(&format!("<text x=\"30\" y=\"{}\" fill=\"#dbe7f5\" font-size=\"15\" font-family=\"sans-serif\">{}</text><rect x=\"30\" y=\"{}\" width=\"520\" height=\"14\" rx=\"7\" fill=\"#16263f\"/><rect x=\"30\" y=\"{}\" width=\"{}\" height=\"14\" rx=\"7\" fill=\"#22d3ee\"/><text x=\"560\" y=\"{}\" fill=\"#a3e635\" font-size=\"16\" font-family=\"sans-serif\">{:.1}</text>",
            y + 18, name, y + 24, y + 24, (r.score * 5.2) as i64, y + 37, r.score));
    }
    out.push_str("</svg>\n");
    out
}

//! Apple and orchard notebook core: storage weeks and variety suitability.
//! Zero external crates.
use crate::json::{escape, fmt_num, get_number, get_string};

#[derive(Debug, Clone)]
pub struct Input {
    pub variety: String,
    pub kg: f64,
    pub storage: String,
    pub intended_use: String,
}

#[derive(Debug, Clone)]
pub struct PlanResult {
    pub variety: String,
    pub storage_weeks: f64,
    pub check_every_days: f64,
    pub apples_estimate: f64,
    pub sweetness: f64,
    pub acidity: f64,
    pub suitability: String,
    pub warnings: Vec<String>,
}

struct Variety {
    fridge_weeks: f64,
    sweetness: f64,
    acidity: f64,
    // eating, baking, sauce, cider scores 1-5
    scores: [f64; 4],
}

fn variety(name: &str) -> Option<Variety> {
    let v = match name {
        "gala" => Variety { fridge_weeks: 8.0, sweetness: 4.0, acidity: 2.0, scores: [5.0, 3.0, 3.0, 2.0] },
        "fuji" => Variety { fridge_weeks: 12.0, sweetness: 5.0, acidity: 2.0, scores: [5.0, 3.0, 2.0, 2.0] },
        "granny_smith" => Variety { fridge_weeks: 16.0, sweetness: 2.0, acidity: 5.0, scores: [3.0, 5.0, 4.0, 4.0] },
        "honeycrisp" => Variety { fridge_weeks: 10.0, sweetness: 4.0, acidity: 3.0, scores: [5.0, 4.0, 3.0, 3.0] },
        "braeburn" => Variety { fridge_weeks: 14.0, sweetness: 3.0, acidity: 4.0, scores: [4.0, 5.0, 4.0, 4.0] },
        "pink_lady" => Variety { fridge_weeks: 12.0, sweetness: 4.0, acidity: 4.0, scores: [5.0, 4.0, 3.0, 3.0] },
        "cox" => Variety { fridge_weeks: 6.0, sweetness: 3.0, acidity: 4.0, scores: [5.0, 3.0, 3.0, 4.0] },
        "bramley" => Variety { fridge_weeks: 12.0, sweetness: 1.0, acidity: 5.0, scores: [1.0, 5.0, 5.0, 3.0] },
        "golden_delicious" => Variety { fridge_weeks: 8.0, sweetness: 4.0, acidity: 2.0, scores: [4.0, 4.0, 5.0, 2.0] },
        "russet" => Variety { fridge_weeks: 10.0, sweetness: 3.0, acidity: 3.0, scores: [4.0, 3.0, 3.0, 5.0] },
        _ => return None,
    };
    Some(v)
}

pub fn demo_input() -> Input {
    Input { variety: "fuji".into(), kg: 5.0, storage: "cellar".into(), intended_use: "eating".into() }
}

pub fn parse_input(src: &str) -> Result<Input, String> {
    let s = |k: &str| get_string(src, k).ok_or_else(|| format!("missing {}", k));
    Ok(Input {
        variety: s("variety")?,
        kg: get_number(src, "kg").ok_or("missing kg")?,
        storage: s("storage")?,
        intended_use: s("intended_use")?,
    })
}

pub fn plan(input: &Input) -> Result<PlanResult, String> {
    let v = variety(&input.variety)
        .ok_or_else(|| format!("unknown variety: {}", input.variety))?;
    if !(input.kg > 0.0) || input.kg > 500.0 {
        return Err("kg must be between 0 and 500".into());
    }
    let (factor, check_every) = match input.storage.as_str() {
        "fridge" => (1.0, 14.0),
        "cellar" => (0.75, 7.0),
        "room" => (0.35, 3.0),
        other => return Err(format!("invalid storage: {}", other)),
    };
    let use_idx = match input.intended_use.as_str() {
        "eating" => 0, "baking" => 1, "sauce" => 2, "cider" => 3,
        other => return Err(format!("invalid intended_use: {}", other)),
    };
    let score = v.scores[use_idx];
    let mut warnings: Vec<String> = vec!["ethylene".into(), "one_bad_apple".into(), "wash".into()];
    if input.storage == "room" { warnings.push("room_short".into()); }
    if input.variety == "bramley" { warnings.push("bramley_cooking".into()); }
    if input.intended_use == "cider" { warnings.push("cider_process".into()); }
    Ok(PlanResult {
        variety: input.variety.clone(),
        storage_weeks: (v.fridge_weeks * factor).round(),
        check_every_days: check_every,
        apples_estimate: (input.kg * 1000.0 / 180.0).round(),
        sweetness: v.sweetness,
        acidity: v.acidity,
        suitability: if score >= 5.0 { "excellent".into() }
                     else if score >= 3.0 { "good".into() } else { "poor".into() },
        warnings,
    })
}

fn arr(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format!("\"{}\"", escape(s))).collect();
    format!("[{}]", inner.join(", "))
}

fn fields(r: &PlanResult) -> Vec<(String, String)> {
    vec![
        ("variety".into(), format!("\"{}\"", r.variety)),
        ("storage_weeks".into(), fmt_num(r.storage_weeks)),
        ("check_every_days".into(), fmt_num(r.check_every_days)),
        ("apples_estimate".into(), fmt_num(r.apples_estimate)),
        ("sweetness".into(), fmt_num(r.sweetness)),
        ("acidity".into(), fmt_num(r.acidity)),
        ("suitability".into(), format!("\"{}\"", r.suitability)),
        ("warnings".into(), arr(&r.warnings)),
    ]
}

pub fn result_json(r: &PlanResult) -> String {
    let parts: Vec<String> = fields(r).iter().map(|(k, v)| format!("\"{}\":{}", k, v)).collect();
    format!("{{{}}}", parts.join(","))
}

pub fn result_json_pretty(r: &PlanResult) -> String {
    let parts: Vec<String> = fields(r).iter().map(|(k, v)| format!("  \"{}\": {}", k, v)).collect();
    format!("{{\n{}\n}}", parts.join(",\n"))
}

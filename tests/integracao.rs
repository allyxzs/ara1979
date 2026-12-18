use ara1979::grafico::grafico_svg;
use ara1979::nucleo::{demo_input, parse_input, plan, Input};

fn input(variety: &str, kg: f64, storage: &str, use_: &str) -> Input {
    Input { variety: variety.into(), kg, storage: storage.into(), intended_use: use_.into() }
}

#[test]
fn demo_fuji_cellar() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.storage_weeks, 9.0);
    assert_eq!(r.check_every_days, 7.0);
    assert_eq!(r.apples_estimate, 28.0);
    assert_eq!(r.suitability, "excellent");
    assert!(r.warnings.iter().any(|w| w == "one_bad_apple"));
}

#[test]
fn storage_factors() {
    assert_eq!(plan(&input("granny_smith", 2.0, "fridge", "baking")).unwrap().storage_weeks, 16.0);
    let room = plan(&input("gala", 2.0, "room", "eating")).unwrap();
    assert_eq!(room.storage_weeks, 3.0);
    assert_eq!(room.check_every_days, 3.0);
    assert!(room.warnings.iter().any(|w| w == "room_short"));
}

#[test]
fn suitability_by_use() {
    assert_eq!(plan(&input("bramley", 3.0, "fridge", "eating")).unwrap().suitability, "poor");
    assert_eq!(plan(&input("bramley", 3.0, "fridge", "sauce")).unwrap().suitability, "excellent");
    assert_eq!(plan(&input("russet", 3.0, "cellar", "cider")).unwrap().suitability, "excellent");
    let cider = plan(&input("russet", 3.0, "cellar", "cider")).unwrap();
    assert!(cider.warnings.iter().any(|w| w == "cider_process"));
    assert_eq!(plan(&input("cox", 1.0, "fridge", "baking")).unwrap().suitability, "good");
}

#[test]
fn validation_and_parse() {
    assert!(plan(&input("red_delicious", 1.0, "fridge", "eating")).is_err());
    assert!(plan(&input("gala", 0.0, "fridge", "eating")).is_err());
    assert!(plan(&input("gala", 1.0, "freezer", "eating")).is_err());
    assert!(plan(&input("gala", 1.0, "fridge", "juice")).is_err());
    let parsed = parse_input(r#"{"variety":"pink_lady","kg":1.8,"storage":"fridge","intended_use":"eating"}"#).unwrap();
    let r = plan(&parsed).unwrap();
    assert_eq!(r.apples_estimate, 10.0);
    assert!(parse_input("{}").is_err());
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("<svg"));
}

#[test]
fn page_i18n_parity_and_readmes() {
    let page = ara1979::web::PAGE;
    assert!(page.contains("localStorage"));
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(page.contains(lab), "{}", lab);
    }
    // same key set in the three dictionaries: count occurrences per language block
    let raw = page.split("var I18N=").nth(1).unwrap().split(";\nvar FIELDS").next().unwrap();
    let mut counts = Vec::new();
    for lang in ["\"en\": {", "\"pt\": {", "\"es\": {"] {
        let start = raw.find(lang).unwrap() + lang.len();
        let rest = &raw[start..];
        let end = rest.find("}, \"").unwrap_or(rest.len() - 1);
        counts.push(rest[..end].matches("\": \"").count());
    }
    assert_eq!(counts[0], counts[1]);
    assert_eq!(counts[1], counts[2]);
    assert!(counts[0] > 20);
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
    }
}

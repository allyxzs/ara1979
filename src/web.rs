//! Local HTTP server: 127.0.0.1 only, std::net, zero crates.
use crate::nucleo::{demo_input, parse_input, plan, result_json};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19790;

// Trilingual page (EN default, PT/ES selector, localStorage).
pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Apple and Orchard Notebook · ara1979</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 85% -10%,#f8717133,transparent),#0b0f17;color:#e8edf5;min-height:100vh}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between;padding:22px clamp(16px,4vw,44px) 6px}
h1{font-size:clamp(26px,4.4vw,42px);margin:0;letter-spacing:-.02em}h1 .num{color:#f87171}
.sub{color:#9fb0c7;margin:6px 0 0;font-size:clamp(14px,2vw,17px)}
.langs{display:flex;gap:6px;background:#141d2d;border:1px solid #26344c;border-radius:999px;padding:5px}
.langs button{border:0;background:transparent;color:#9fb0c7;padding:7px 15px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#f87171;color:#0b0f17}
main{padding:18px clamp(16px,4vw,44px) 34px;max-width:1180px;margin:0 auto}
.card{background:linear-gradient(160deg,#16202f,#101826);border:1px solid #26344c;border-radius:22px;padding:22px;box-shadow:0 18px 44px #0008;backdrop-filter:blur(6px)}
.hero{text-align:center}.hero svg{max-width:100%;height:auto}.hero p{color:#f87171;font-weight:700;margin:8px 0 0}
.form{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin-top:4px}
label{display:flex;flex-direction:column;gap:7px;font-size:13px;font-weight:700;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em}
input,select{background:#0d1420;border:1px solid #2b3c58;color:#e8edf5;border-radius:13px;padding:12px 13px;font-size:16px;width:100%}
.actions{display:flex;flex-wrap:wrap;gap:11px;margin-top:18px}
button.go{background:#f87171;color:#0b0f17;border:0;border-radius:999px;padding:13px 26px;font-size:16px;font-weight:800;cursor:pointer}
button.ghost{background:transparent;color:#f87171;border:1.5px solid #f87171;border-radius:999px;padding:12px 22px;font-size:15px;font-weight:700;cursor:pointer}
.note{margin-top:16px;background:#f8717114;border:1px solid #f8717155;border-radius:14px;padding:12px 15px;color:#d7e1ef;font-size:14px;text-align:left}
.danger{margin-top:16px;background:#3a1414;border:2px solid #f87171;border-radius:14px;padding:14px 16px;color:#fecaca;font-size:15px;font-weight:700;text-align:left}
h2{margin:0 0 14px;font-size:20px}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(158px,1fr));gap:12px}
.stat{background:#0d1420;border:1px solid #26344c;border-radius:16px;padding:14px}.stat b{display:block;font-size:24px;color:#f87171;word-break:break-word}
.stat span{font-size:12px;color:#9fb0c7;text-transform:uppercase;letter-spacing:.06em;font-weight:700}
.warn{grid-column:1/-1;background:#2a1a12;border:1px solid #b4530955;border-radius:14px;padding:12px 15px;color:#fcd9b8}
footer{padding:0 clamp(16px,4vw,44px) 26px;color:#7286a0;font-size:13px;text-align:center}
.wrap{display:grid;grid-template-columns:1fr;gap:18px}.hero svg{width:min(620px,100%);height:auto}.form{grid-template-columns:repeat(auto-fit,minmax(180px,1fr))}body{background:linear-gradient(180deg,#1a0f10,#0b0f17 55%)}
</style></head><body>
<header><div><h1><span class="num">ara1979</span> <span id="t-title"></span></h1><p class="sub" id="t-subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<main><div class="wrap">
<section class="card hero"><svg viewBox="0 0 340 220" width="340" height="220" role="img" aria-label="orchard tree rows"><rect x="0" y="30" width="340" height="190" fill="#0d1a12"/><circle cx="300" cy="34" r="17" fill="#fde68a"/><line x1="42" y1="71" x2="42" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="42" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="36" cy="60" r="4" fill="#f87171"/><circle cx="48" cy="55" r="4" fill="#f87171"/><circle cx="44" cy="64" r="4" fill="#ef4444"/><line x1="85" y1="71" x2="85" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="85" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="79" cy="60" r="4" fill="#f87171"/><circle cx="91" cy="55" r="4" fill="#f87171"/><circle cx="87" cy="64" r="4" fill="#ef4444"/><line x1="128" y1="71" x2="128" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="128" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="122" cy="60" r="4" fill="#f87171"/><circle cx="134" cy="55" r="4" fill="#f87171"/><circle cx="130" cy="64" r="4" fill="#ef4444"/><line x1="171" y1="71" x2="171" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="171" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="165" cy="60" r="4" fill="#f87171"/><circle cx="177" cy="55" r="4" fill="#f87171"/><circle cx="173" cy="64" r="4" fill="#ef4444"/><line x1="214" y1="71" x2="214" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="214" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="208" cy="60" r="4" fill="#f87171"/><circle cx="220" cy="55" r="4" fill="#f87171"/><circle cx="216" cy="64" r="4" fill="#ef4444"/><line x1="257" y1="71" x2="257" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="257" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="251" cy="60" r="4" fill="#f87171"/><circle cx="263" cy="55" r="4" fill="#f87171"/><circle cx="259" cy="64" r="4" fill="#ef4444"/><line x1="300" y1="71" x2="300" y2="87" stroke="#4a3520" stroke-width="4"/><circle cx="300" cy="58" r="13" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="294" cy="60" r="4" fill="#f87171"/><circle cx="306" cy="55" r="4" fill="#f87171"/><circle cx="302" cy="64" r="4" fill="#ef4444"/><line x1="54" y1="117" x2="54" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="54" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="45" cy="100" r="4" fill="#f87171"/><circle cx="63" cy="95" r="4" fill="#f87171"/><circle cx="56" cy="107" r="4" fill="#ef4444"/><line x1="97" y1="117" x2="97" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="97" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="88" cy="100" r="4" fill="#f87171"/><circle cx="106" cy="95" r="4" fill="#f87171"/><circle cx="99" cy="107" r="4" fill="#ef4444"/><line x1="140" y1="117" x2="140" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="140" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="131" cy="100" r="4" fill="#f87171"/><circle cx="149" cy="95" r="4" fill="#f87171"/><circle cx="142" cy="107" r="4" fill="#ef4444"/><line x1="183" y1="117" x2="183" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="183" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="174" cy="100" r="4" fill="#f87171"/><circle cx="192" cy="95" r="4" fill="#f87171"/><circle cx="185" cy="107" r="4" fill="#ef4444"/><line x1="226" y1="117" x2="226" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="226" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="217" cy="100" r="4" fill="#f87171"/><circle cx="235" cy="95" r="4" fill="#f87171"/><circle cx="228" cy="107" r="4" fill="#ef4444"/><line x1="269" y1="117" x2="269" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="269" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="260" cy="100" r="4" fill="#f87171"/><circle cx="278" cy="95" r="4" fill="#f87171"/><circle cx="271" cy="107" r="4" fill="#ef4444"/><line x1="312" y1="117" x2="312" y2="133" stroke="#4a3520" stroke-width="4"/><circle cx="312" cy="98" r="19" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="303" cy="100" r="4" fill="#f87171"/><circle cx="321" cy="95" r="4" fill="#f87171"/><circle cx="314" cy="107" r="4" fill="#ef4444"/><line x1="42" y1="163" x2="42" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="42" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="30" cy="140" r="4" fill="#f87171"/><circle cx="54" cy="135" r="4" fill="#f87171"/><circle cx="44" cy="150" r="4" fill="#ef4444"/><line x1="85" y1="163" x2="85" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="85" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="73" cy="140" r="4" fill="#f87171"/><circle cx="97" cy="135" r="4" fill="#f87171"/><circle cx="87" cy="150" r="4" fill="#ef4444"/><line x1="128" y1="163" x2="128" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="128" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="116" cy="140" r="4" fill="#f87171"/><circle cx="140" cy="135" r="4" fill="#f87171"/><circle cx="130" cy="150" r="4" fill="#ef4444"/><line x1="171" y1="163" x2="171" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="171" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="159" cy="140" r="4" fill="#f87171"/><circle cx="183" cy="135" r="4" fill="#f87171"/><circle cx="173" cy="150" r="4" fill="#ef4444"/><line x1="214" y1="163" x2="214" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="214" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="202" cy="140" r="4" fill="#f87171"/><circle cx="226" cy="135" r="4" fill="#f87171"/><circle cx="216" cy="150" r="4" fill="#ef4444"/><line x1="257" y1="163" x2="257" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="257" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="245" cy="140" r="4" fill="#f87171"/><circle cx="269" cy="135" r="4" fill="#f87171"/><circle cx="259" cy="150" r="4" fill="#ef4444"/><line x1="300" y1="163" x2="300" y2="179" stroke="#4a3520" stroke-width="4"/><circle cx="300" cy="138" r="25" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="288" cy="140" r="4" fill="#f87171"/><circle cx="312" cy="135" r="4" fill="#f87171"/><circle cx="302" cy="150" r="4" fill="#ef4444"/><line x1="54" y1="209" x2="54" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="54" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="39" cy="180" r="4" fill="#f87171"/><circle cx="69" cy="175" r="4" fill="#f87171"/><circle cx="56" cy="193" r="4" fill="#ef4444"/><line x1="97" y1="209" x2="97" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="97" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="82" cy="180" r="4" fill="#f87171"/><circle cx="112" cy="175" r="4" fill="#f87171"/><circle cx="99" cy="193" r="4" fill="#ef4444"/><line x1="140" y1="209" x2="140" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="140" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="125" cy="180" r="4" fill="#f87171"/><circle cx="155" cy="175" r="4" fill="#f87171"/><circle cx="142" cy="193" r="4" fill="#ef4444"/><line x1="183" y1="209" x2="183" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="183" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="168" cy="180" r="4" fill="#f87171"/><circle cx="198" cy="175" r="4" fill="#f87171"/><circle cx="185" cy="193" r="4" fill="#ef4444"/><line x1="226" y1="209" x2="226" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="226" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="211" cy="180" r="4" fill="#f87171"/><circle cx="241" cy="175" r="4" fill="#f87171"/><circle cx="228" cy="193" r="4" fill="#ef4444"/><line x1="269" y1="209" x2="269" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="269" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="254" cy="180" r="4" fill="#f87171"/><circle cx="284" cy="175" r="4" fill="#f87171"/><circle cx="271" cy="193" r="4" fill="#ef4444"/><line x1="312" y1="209" x2="312" y2="225" stroke="#4a3520" stroke-width="4"/><circle cx="312" cy="178" r="31" fill="#14532d" stroke="#22c55e" stroke-width="2"/><circle cx="297" cy="180" r="4" fill="#f87171"/><circle cx="327" cy="175" r="4" fill="#f87171"/><circle cx="314" cy="193" r="4" fill="#ef4444"/></svg><p id="t-hero"></p><div class="note" id="t-note"></div></section>
<section class="card"><form class="form" id="form"></form>
<div class="actions"><button class="go" id="run"></button><button class="ghost" id="demo"></button></div></section>
</div>
<section class="card" style="margin-top:22px"><h2 id="t-result"></h2><div class="grid" id="out"></div></section>
</main><footer id="t-footer"></footer>
<script>
var I18N={"en": {"title": "Apple and Orchard Notebook", "subtitle": "Varieties, storage weeks and best use", "hero": "Orchard rows: four lines of trees, red fruit in green crowns", "note": "Storage weeks assume sound, unbruised fruit kept cool and dark. Check regularly — one bad apple spoils the batch. Wash before eating.", "run": "Plan storage", "demo": "Load demo", "result": "Notebook entry", "footer": "Local and private · 127.0.0.1 only · zero dependencies", "f_variety": "Variety", "f_kg": "Weight (kg)", "f_storage": "Storage", "f_intended_use": "Intended use", "opt_gala": "Gala", "opt_fuji": "Fuji", "opt_granny_smith": "Granny Smith", "opt_honeycrisp": "Honeycrisp", "opt_braeburn": "Braeburn", "opt_pink_lady": "Pink Lady", "opt_cox": "Cox's Orange Pippin", "opt_bramley": "Bramley", "opt_golden_delicious": "Golden Delicious", "opt_russet": "Russet", "opt_fridge": "Fridge", "opt_cellar": "Cellar / cool shed", "opt_room": "Room temperature", "opt_eating": "Eating fresh", "opt_baking": "Baking", "opt_sauce": "Sauce", "opt_cider": "Cider", "r_variety": "Variety", "r_storage_weeks": "Storage (weeks)", "r_check_every_days": "Check every (days)", "r_apples_estimate": "Apples (estimate)", "r_sweetness": "Sweetness (1-5)", "r_acidity": "Acidity (1-5)", "r_suitability": "Suitability", "r_warnings": "Warnings", "v_excellent": "Excellent choice", "v_good": "Good choice", "v_poor": "Poor choice - pick another variety", "w_ethylene": "Apples release ethylene - store away from potatoes, carrots and leafy greens.", "w_one_bad_apple": "Check on schedule and remove soft or mouldy apples at once - one bad apple spoils the batch.", "w_room_short": "Room temperature storage is short - eat soon or move to the fridge.", "w_bramley_cooking": "Bramley is a cooking apple - very tart raw, superb baked and in sauce.", "w_cider_process": "Cider - follow a tested food-safe process; wild fermentation is unpredictable.", "w_wash": "Wash apples before eating; store unwashed to keep the natural bloom."}, "pt": {"title": "Apple and Orchard Notebook", "subtitle": "Variedades, semanas de guarda e melhor uso", "hero": "Fileiras do pomar: quatro linhas de árvores, fruta vermelha em copas verdes", "note": "Semanas de guarda supõem fruta sã, sem machucados, fresca e no escuro. Confira regularmente — uma maçã podre estraga o lote. Lave antes de comer.", "run": "Planejar guarda", "demo": "Carregar demo", "result": "Registro do caderno", "footer": "Local e privado · só 127.0.0.1 · zero dependências", "f_variety": "Variedade", "f_kg": "Peso (kg)", "f_storage": "Armazenamento", "f_intended_use": "Uso pretendido", "opt_gala": "Gala", "opt_fuji": "Fuji", "opt_granny_smith": "Granny Smith", "opt_honeycrisp": "Honeycrisp", "opt_braeburn": "Braeburn", "opt_pink_lady": "Pink Lady", "opt_cox": "Cox's Orange Pippin", "opt_bramley": "Bramley", "opt_golden_delicious": "Golden Delicious", "opt_russet": "Russet", "opt_fridge": "Geladeira", "opt_cellar": "Adega / galpão fresco", "opt_room": "Temperatura ambiente", "opt_eating": "Comer fresca", "opt_baking": "Assar", "opt_sauce": "Molho / purê", "opt_cider": "Cidra", "r_variety": "Variedade", "r_storage_weeks": "Guarda (semanas)", "r_check_every_days": "Conferir a cada (dias)", "r_apples_estimate": "Maçãs (estimativa)", "r_sweetness": "Doçura (1–5)", "r_acidity": "Acidez (1–5)", "r_suitability": "Adequação", "r_warnings": "Alertas", "v_excellent": "Excelente escolha", "v_good": "Boa escolha", "v_poor": "Escolha fraca - pegue outra variedade", "w_ethylene": "Maçãs liberam etileno - guarde longe de batatas, cenouras e folhas verdes.", "w_one_bad_apple": "Confira no prazo e retire maçãs moles ou mofadas na hora - uma podre estraga o lote.", "w_room_short": "Guarda em temperatura ambiente é curta - coma logo ou leve à geladeira.", "w_bramley_cooking": "Bramley é maçã de cozinhar - muito ácida crua, soberba assada e em molho.", "w_cider_process": "Cidra - siga um processo testado e seguro; fermentação selvagem é imprevisível.", "w_wash": "Lave as maçãs antes de comer; guarde sem lavar para manter a película natural."}, "es": {"title": "Apple and Orchard Notebook", "subtitle": "Variedades, semanas de guarda y mejor uso", "hero": "Filas del huerto: cuatro líneas de árboles, fruta roja en copas verdes", "note": "Las semanas de guarda suponen fruta sana, sin golpes, fresca y a oscuras. Revisa con regularidad — una manzana podrida arruina el lote. Lava antes de comer.", "run": "Planificar guarda", "demo": "Cargar demo", "result": "Entrada del cuaderno", "footer": "Local y privado · solo 127.0.0.1 · cero dependencias", "f_variety": "Variedad", "f_kg": "Peso (kg)", "f_storage": "Almacenamiento", "f_intended_use": "Uso previsto", "opt_gala": "Gala", "opt_fuji": "Fuji", "opt_granny_smith": "Granny Smith", "opt_honeycrisp": "Honeycrisp", "opt_braeburn": "Braeburn", "opt_pink_lady": "Pink Lady", "opt_cox": "Cox's Orange Pippin", "opt_bramley": "Bramley", "opt_golden_delicious": "Golden Delicious", "opt_russet": "Russet", "opt_fridge": "Nevera", "opt_cellar": "Bodega / cobertizo fresco", "opt_room": "Temperatura ambiente", "opt_eating": "Comer fresca", "opt_baking": "Hornear", "opt_sauce": "Salsa / puré", "opt_cider": "Sidra", "r_variety": "Variedad", "r_storage_weeks": "Guarda (semanas)", "r_check_every_days": "Revisar cada (días)", "r_apples_estimate": "Manzanas (estimación)", "r_sweetness": "Dulzor (1–5)", "r_acidity": "Acidez (1–5)", "r_suitability": "Adecuación", "r_warnings": "Avisos", "v_excellent": "Excelente elección", "v_good": "Buena elección", "v_poor": "Elección débil - elige otra variedad", "w_ethylene": "Las manzanas liberan etileno - guarda lejos de patatas, zanahorias y hojas verdes.", "w_one_bad_apple": "Revisa a tiempo y retira manzanas blandas o con moho enseguida - una podrida arruina el lote.", "w_room_short": "La guarda a temperatura ambiente es corta - come pronto o lleva a la nevera.", "w_bramley_cooking": "Bramley es manzana de cocinar - muy ácida cruda, soberbia horneada y en salsa.", "w_cider_process": "Sidra - sigue un proceso probado y seguro; la fermentación salvaje es impredecible.", "w_wash": "Lava las manzanas antes de comer; guarda sin lavar para mantener la película natural."}};
var FIELDS=[{"id": "variety", "type": "select", "options": ["gala", "fuji", "granny_smith", "honeycrisp", "braeburn", "pink_lady", "cox", "bramley", "golden_delicious", "russet"], "default": "fuji"}, {"id": "kg", "type": "number", "options": null, "default": 5}, {"id": "storage", "type": "select", "options": ["fridge", "cellar", "room"], "default": "cellar"}, {"id": "intended_use", "type": "select", "options": ["eating", "baking", "sauce", "cider"], "default": "eating"}];
var lang=localStorage.getItem("ara1979-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k;}
function buildForm(){
  var f=document.getElementById("form");f.innerHTML="";
  FIELDS.forEach(function(fd){
    var lab=document.createElement("label");lab.textContent=t("f_"+fd.id);
    var inp;
    if(fd.type==="select"){inp=document.createElement("select");
      fd.options.forEach(function(o){var op=document.createElement("option");op.value=o;op.textContent=t("opt_"+o);inp.appendChild(op);});
    }else{inp=document.createElement("input");inp.type="number";inp.step="any";}
    inp.id="in-"+fd.id;inp.value=fd.default;lab.appendChild(inp);f.appendChild(lab);
  });
}
function applyLang(){
  document.documentElement.lang=lang==="pt"?"pt-BR":lang;
  ["title","subtitle","hero","note","result","footer"].forEach(function(k){
    document.getElementById("t-"+k).textContent=t(k);});
  document.getElementById("run").textContent=t("run");
  document.getElementById("demo").textContent=t("demo");
  document.querySelectorAll(".langs button").forEach(function(b){
    b.classList.toggle("on",b.dataset.lang===lang);});
  var vals={};FIELDS.forEach(function(fd){var el=document.getElementById("in-"+fd.id);if(el)vals[fd.id]=el.value;});
  buildForm();
  FIELDS.forEach(function(fd){if(vals[fd.id]!==undefined)document.getElementById("in-"+fd.id).value=vals[fd.id];});
}
function fmt(v){
  if(Array.isArray(v))return v.map(function(x){return t("w_"+x)!==("w_"+x)?t("w_"+x):x;}).join(" ");
  if(v&&typeof v==="object")return Object.keys(v).map(function(k){return k.replace(/_/g," ")+": "+v[k];}).join(" · ");
  if(typeof v==="string"&&t("v_"+v)!==("v_"+v))return t("v_"+v);
  return String(v);
}
function render(data){
  var out=document.getElementById("out");out.innerHTML="";
  if(data.error){var e=document.createElement("div");e.className="warn";e.textContent=data.error;out.appendChild(e);return;}
  Object.keys(data).forEach(function(k){
    if(k==="warnings"&&(!data[k]||!data[k].length))return;
    var d=document.createElement("div");
    if(k==="warnings"){d.className="warn";d.textContent=t("r_warnings")+": "+fmt(data[k]);}
    else{d.className="stat";var b=document.createElement("b");b.textContent=fmt(data[k]);
      var s=document.createElement("span");s.textContent=t("r_"+k)!==("r_"+k)?t("r_"+k):k.replace(/_/g," ");
      d.appendChild(b);d.appendChild(s);}
    out.appendChild(d);
  });
}
function payload(){
  var p={};FIELDS.forEach(function(fd){var v=document.getElementById("in-"+fd.id).value;
    p[fd.id]=fd.type==="select"?v:Number(v);});return p;
}
document.getElementById("run").addEventListener("click",function(){
  fetch("/api/orchard",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload())})
    .then(function(r){return r.json();}).then(render);
});
document.getElementById("demo").addEventListener("click",function(){
  fetch("/api/demo").then(function(r){return r.json();}).then(render);
});
document.querySelectorAll(".langs button").forEach(function(b){
  b.addEventListener("click",function(){lang=b.dataset.lang;
    localStorage.setItem("ara1979-lang",lang);applyLang();});
});
applyLang();
fetch("/api/demo").then(function(r){return r.json();}).then(render);
</script></body></html>
"##;

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = if code == 200 { "200 OK" } else if code == 400 { "400 Bad Request" } else { "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status, ctype, body.len(), body);
}

fn handle(mut stream: std::net::TcpStream, port: u16) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut body_start = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if body_start.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        body_start = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(start) = body_start {
                    if buf.len() >= start + content_length {
                        break;
                    }
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => respond(&mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara1979\",\"porta\":{}}}", port)),
        ("GET", "/api/demo") => {
            let r = plan(&demo_input()).unwrap();
            respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r));
        }
        ("POST", "/api/orchard") => match parse_input(body).and_then(|i| plan(&i)) {
            Ok(r) => respond(&mut stream, 200, "application/json; charset=utf-8", &result_json(&r)),
            Err(e) => respond(&mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"error\":\"{}\"}}", crate::json::escape(&e))),
        },
        _ => respond(&mut stream, 404, "application/json; charset=utf-8", "{\"error\":\"not found\"}"),
    }
}

pub fn serve() -> std::io::Result<()> {
    let port: u16 = std::env::var("ARA_PORT").ok()
        .and_then(|v| v.parse().ok()).unwrap_or(PORT);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let actual = listener.local_addr()?.port();
    println!("ara1979 http://127.0.0.1:{}", actual);
    let _ = std::io::stdout().flush();
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s, actual));
        }
    }
    Ok(())
}

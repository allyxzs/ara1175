//! Trilingual page for ARA 1175 (EN default, PT, ES).
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1175 — Neurodiversity Companion</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% -10%,#c4b5fd33,transparent),radial-gradient(820px 520px at 112% 112%,#f0abfc33,transparent),#150e2e;color:#f3efff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#f3efff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#c4b5fd,#f0abfc);color:#2a1650}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#c9bdf2;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);margin-top:18px}
.big{font-size:68px;font-weight:800;line-height:1}.unit{color:#c4b5fd;font-size:24px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px}
.kpi b{font-size:30px;display:block;overflow-wrap:anywhere}.kpi span{color:#c9bdf2;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #c4b5fd}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#f3efff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 22px;font-weight:800;background:linear-gradient(90deg,#c4b5fd,#f0abfc);color:#2a1650;cursor:pointer;margin-top:12px}
.note{color:#c9bdf2;font-size:14px;line-height:1.55;margin-top:16px}
.hero{display:grid;grid-template-columns:minmax(260px,420px) 1fr;gap:20px;align-items:center}@media(max-width:760px){.hero{grid-template-columns:1fr}}#spiral{width:100%;height:auto}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1175</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2><div class="hero"><svg id="spiral" viewBox="0 0 400 400" role="img"></svg><div><div class="big"><span id="score">–</span><span class="unit"> / 100</span></div><p><span data-i18n="score"></span>: <strong id="level">–</strong></p></div></div></section>
<section class="card"><h2 data-i18n="indicators"></h2><div class="kpis" id="kpis"></div>
<h2 data-i18n="items"></h2><div id="rows"></div>
<h2 data-i18n="tips"></h2><ul id="tips"></ul></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button>
<p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p>
</div>
<script>
const I18N={
en:{title:"Neurodiversity Companion",subtitle:"Plan the day around energy and sensory load: each activity costs something, rest gives back — the spiral shows where the day stretches. Private and offline.",hero:"Energy spiral",indicators:"Day indicators",items:"Activities by load",try:"Plan your day",tryhint:"Paste JSON like the example ({\"activities\":[...]}) with minutes, energy and sensory 0-10.",analyze:"Plan",score:"Balance",tips:"Gentle next steps",k_count:"Activities",k_minutes:"Total minutes",k_rest:"Rest minutes",balanced:"balanced",stretched:"stretched",overloaded:"overloaded",focus:"focus",social:"social",errand:"errand",rest:"rest",creative:"creative",add_break:"Add a real break after the heaviest activity",lower_sensory:"Lower sensory input: light, noise, crowds",protect_focus:"Protect one focus block with a clear end",keep_rhythm:"Rhythm looks kind — keep the pauses you planned",ok:"Plan updated.",err:"Invalid JSON or activities.",limits:"Honest limits: a local, private organizer based only on what you write down. It does not diagnose anything and does not replace a health, education or support professional; if you are in crisis or at risk, seek qualified help or local emergency services."},
pt:{title:"Companheiro de Neurodiversidade",subtitle:"Planeje o dia em torno de energia e carga sensorial: cada atividade custa algo, o descanso devolve — a espiral mostra onde o dia estica. Privado e offline.",hero:"Espiral de energia",indicators:"Indicadores do dia",items:"Atividades por carga",try:"Planeje seu dia",tryhint:"Cole JSON como o exemplo ({\"activities\":[...]}) com minutos, energia e sensorial 0-10.",analyze:"Planejar",score:"Equilíbrio",tips:"Próximos passos gentis",k_count:"Atividades",k_minutes:"Minutos totais",k_rest:"Minutos de descanso",balanced:"equilibrado",stretched:"esticado",overloaded:"sobrecarregado",focus:"foco",social:"social",errand:"tarefa externa",rest:"descanso",creative:"criativo",add_break:"Adicione uma pausa real após a atividade mais pesada",lower_sensory:"Reduza estímulos: luz, ruído, multidões",protect_focus:"Proteja um bloco de foco com fim claro",keep_rhythm:"O ritmo parece gentil — mantenha as pausas planejadas",ok:"Plano atualizado.",err:"JSON ou atividades inválidas.",limits:"Limites honestos: organizador local e privado, baseado só no que você registra. Não diagnostica nada e não substitui profissional de saúde, educação ou apoio; em crise ou risco, procure ajuda qualificada ou emergência local."},
es:{title:"Compañero de Neurodiversidad",subtitle:"Planifica el día en torno a energía y carga sensorial: cada actividad cuesta algo, el descanso devuelve; la espiral muestra dónde se estira el día. Privado y sin conexión.",hero:"Espiral de energía",indicators:"Indicadores del día",items:"Actividades por carga",try:"Planifica tu día",tryhint:"Pega JSON como el ejemplo ({\"activities\":[...]}) con minutos, energía y sensorial 0-10.",analyze:"Planificar",score:"Equilibrio",tips:"Próximos pasos amables",k_count:"Actividades",k_minutes:"Minutos totales",k_rest:"Minutos de descanso",balanced:"equilibrado",stretched:"estirado",overloaded:"sobrecargado",focus:"concentración",social:"social",errand:"recado",rest:"descanso",creative:"creativo",add_break:"Añade una pausa real tras la actividad más pesada",lower_sensory:"Reduce estímulos: luz, ruido, multitudes",protect_focus:"Protege un bloque de concentración con fin claro",keep_rhythm:"El ritmo parece amable: mantén las pausas previstas",ok:"Plan actualizado.",err:"JSON o actividades no válidos.",limits:"Límites honestos: organizador local y privado, basado solo en lo que registras. No diagnostica nada y no sustituye a un profesional de salud, educación o apoyo; en crisis o riesgo, busca ayuda cualificada o emergencias locales."}};
let lang=localStorage.getItem("ara1175-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const d=data,t=I18N[lang];
 document.getElementById("score").textContent=d.score;
 document.getElementById("level").textContent=t[d.level]||d.level;
 document.getElementById("kpis").innerHTML=d.kpis.map(k=>'<div class="kpi"><span>'+t[k.key]+'</span><b>'+esc(k.value)+'</b></div>').join("");
 document.getElementById("rows").innerHTML=d.items.map(it=>'<div class="row"><strong>'+esc(it.name)+'</strong><span>'+(t[it.tag]||esc(it.tag))+" · "+it.value+" · "+esc(it.detail)+'</span></div>').join("");
 document.getElementById("tips").innerHTML=d.tips.map(x=>"<li>"+t[x]+"</li>").join("");
 let pts="";for(let i=0;i<=140;i++){const a=i/140*Math.PI*5.2,r=12+i/140*168;pts+=(200+r*Math.cos(a)).toFixed(1)+","+(200+r*Math.sin(a)).toFixed(1)+" ";}
 let dots=d.items.map((it,i)=>{const a=(i+1)/(d.items.length+1)*Math.PI*5.2,r=30+Math.min(160,it.value*9);return '<circle cx="'+(200+r*Math.cos(a)).toFixed(1)+'" cy="'+(200+r*Math.sin(a)).toFixed(1)+'" r="'+(9+it.value)+'" fill="ACCENT" fill-opacity=".75" stroke="#fff"/>';}).join("");
 document.getElementById("spiral").innerHTML='<polyline points="'+pts+'" fill="none" stroke="ACCENT2" stroke-width="5" stroke-linecap="round" opacity=".8"/>'+dots+'<circle cx="200" cy="200" r="26" fill="ACCENT"/><text x="200" y="208" text-anchor="middle" font-size="20" font-weight="800" fill="#1b0f38">'+d.score+'</text>';
}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1175-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"activities": [{"name": "Deep work block", "kind": "focus", "minutes": 90, "energy": 7, "sensory": 3}, {"name": "Team meeting", "kind": "social", "minutes": 60, "energy": 6, "sensory": 8}, {"name": "Supermarket run", "kind": "errand", "minutes": 45, "energy": 5, "sensory": 9}, {"name": "Quiet rest", "kind": "rest", "minutes": 60, "energy": 1, "sensory": 1}, {"name": "Drawing", "kind": "creative", "minutes": 50, "energy": 3, "sensory": 2}, {"name": "Evening walk", "kind": "rest", "minutes": 30, "energy": 2, "sensory": 3}]},null,2);
apply();
</script></body></html>
"##;

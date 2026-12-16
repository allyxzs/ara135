//! UI: azul-noite escuro, cartões grandes arredondados, acentos neon
//! coloridos pontuais (um por conceito). Escolher conceito + idade,
//! ler a explicação em camadas e jogar o quiz.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 135 — Ensino para Crianças</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;
background:radial-gradient(800px 460px at 12% -10%,#1d3a6e 0,transparent 55%),
radial-gradient(700px 420px at 105% 8%,#3b1d5e 0,transparent 52%),
radial-gradient(600px 500px at 50% 115%,#0d3b3a 0,transparent 55%),#0a1122;color:#eef4ff;min-height:100vh}
header{max-width:1080px;margin:0 auto;padding:30px 22px 4px;text-align:center}
h1{margin:0;font-size:35px;letter-spacing:-.5px}h1 .n{color:#38bdf8}
.sub{color:#9db4d8;margin:8px auto 0;max-width:620px;line-height:1.5}
main{max-width:1080px;margin:0 auto;padding:18px 22px 42px}
.idades{display:flex;gap:10px;justify-content:center;flex-wrap:wrap;margin:14px 0 20px}
.idade{border:1px solid #ffffff2e;background:#ffffff0f;backdrop-filter:blur(8px);
border-radius:999px;padding:10px 22px;font-size:16px;color:#dbeafe;cursor:pointer}
.idade.ativa{background:linear-gradient(135deg,#38bdf8,#818cf8);color:#081226;
font-weight:800;border-color:transparent;box-shadow:0 0 24px #38bdf866}
.grade{display:grid;grid-template-columns:repeat(auto-fit,minmax(215px,1fr));gap:16px}
.cartao{background:linear-gradient(165deg,#ffffff16,#ffffff05);border:1px solid #ffffff24;
border-radius:26px;padding:22px;cursor:pointer;backdrop-filter:blur(10px);
box-shadow:0 16px 36px #0009;transition:transform .15s;text-align:left;color:inherit;font:inherit;width:100%}
.cartao:hover{transform:translateY(-3px)}
.cartao .bola{width:52px;height:52px;border-radius:18px;display:flex;align-items:center;
justify-content:center;font-size:26px;font-weight:800;color:#081226;margin-bottom:12px}
.cartao h3{margin:0 0 4px;font-size:21px}.cartao p{margin:0;color:#9db4d8;font-size:14px}
.cartao.selecionado{outline:3px solid var(--cor)}
.palco{margin-top:20px;background:linear-gradient(165deg,#ffffff14,#ffffff05);
border:1px solid #ffffff24;border-radius:30px;padding:30px;backdrop-filter:blur(12px);box-shadow:0 20px 44px #000a}
.palco h2{margin:0;font-size:32px}.palco .faixa{color:var(--cor);font-weight:700;
text-transform:uppercase;letter-spacing:2px;font-size:13px}
#explicacao{font-size:20px;line-height:1.6;margin:16px 0}
.camadas{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:14px;margin-top:8px}
.mini{background:#0d1730aa;border:1px solid #ffffff1c;border-radius:20px;padding:18px;line-height:1.55}
.mini h4{margin:0 0 8px;font-size:13px;text-transform:uppercase;letter-spacing:2px;color:var(--cor)}
.quiz{margin-top:22px}.quiz h3{font-size:22px;margin:0 0 6px}
.placar{font-size:15px;color:#9db4d8;margin-bottom:14px}.placar b{color:#4ade80;font-size:19px}
.pergunta{background:#0d1730aa;border:1px solid #ffffff1c;border-radius:20px;padding:18px;margin-bottom:14px}
.pergunta p{margin:0 0 12px;font-size:18px;font-weight:600}
.opcoes{display:flex;gap:10px;flex-wrap:wrap}
.opcao{border:1px solid #ffffff30;background:#ffffff10;border-radius:999px;
padding:10px 18px;color:#eef4ff;font-size:15px;cursor:pointer}
.opcao:hover{background:#ffffff1e}
.opcao.certa{background:#14532d;border-color:#4ade80;color:#bbf7d0;font-weight:700}
.opcao.errada{background:#5b1a24;border-color:#fb7185;color:#fecdd3}
.retorno{margin-top:10px;color:#c7d6f2;line-height:1.5}
footer{max-width:1080px;margin:0 auto;padding:0 22px 34px;color:#7d93b8;font-size:13px;text-align:center}
</style></head><body>
<header>
<h1><span class="n">135</span> Ensino para Crianças</h1>
<p class="sub">Conceitos difíceis explicados para os pequenos, em camadas por
idade — com analogia, exemplo, curiosidade, atividade segura e quiz.</p>
</header>
<main>
<nav class="idades" id="idades" aria-label="Idade da criança"></nav>
<section class="grade" id="grade" aria-label="Conceitos"></section>
<section class="palco" id="palco" style="--cor:#38bdf8">
<div class="faixa" id="faixa">…</div>
<h2 id="nome">Escolha um conceito</h2>
<p id="explicacao"></p>
<div class="camadas">
<div class="mini"><h4>Analogia</h4><div id="analogia"></div></div>
<div class="mini"><h4>Exemplo</h4><div id="exemplo"></div></div>
<div class="mini"><h4>Curiosidade</h4><div id="curiosidade"></div></div>
<div class="mini"><h4>Atividade segura</h4><div id="atividade"></div></div>
</div>
<div class="quiz"><h3>Quiz rápido</h3>
<p class="placar" id="placar"></p><div id="quiz"></div></div>
</section>
</main>
<footer>ARA 135 · explicações locais em camadas por idade · atividades sempre com um adulto por perto · 127.0.0.1:1350</footer>
<script>
var esc=function(s){return String(s).replace(/[&<>"]/g,function(c){
return {"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]})};
var idade=8,conceitoAtual="gravidade",acertos=0,respondidas=0,totalQuiz=0;
var IDADES=[[5,"4–6 anos"],[8,"7–9 anos"],[11,"10–12 anos"]];
function desenharIdades(){
  document.getElementById("idades").innerHTML=IDADES.map(function(x){
    return '<button class="idade'+(x[0]===idade?" ativa":"")+'" data-i="'+x[0]+'">'+x[1]+"</button>"}).join("");
  document.querySelectorAll(".idade").forEach(function(b){
    b.onclick=function(){idade=Number(b.dataset.i);desenharIdades();explicar()}});
}
function desenharGrade(lista){
  document.getElementById("grade").innerHTML=lista.map(function(c){
    return '<button class="cartao'+(c.id===conceitoAtual?" selecionado":"")+
      '" data-id="'+c.id+'" style="--cor:'+c.cor+'">'+
      '<span class="bola" style="background:'+c.cor+'">'+esc(c.nome.charAt(0))+"</span>"+
      "<h3>"+esc(c.nome)+"</h3><p>"+esc(c.area)+"</p></button>"}).join("");
  document.querySelectorAll(".cartao").forEach(function(b){
    b.onclick=function(){conceitoAtual=b.dataset.id;
      document.querySelectorAll(".cartao").forEach(function(x){
        x.classList.toggle("selecionado",x.dataset.id===conceitoAtual)});
      explicar()}});
}
function placar(){
  document.getElementById("placar").innerHTML=respondidas===0?
    "Toque numa resposta para jogar.":
    "Placar: <b>"+acertos+" de "+totalQuiz+"</b> acertos"+
    (respondidas===totalQuiz?(acertos===totalQuiz?" — perfeito!":" — tente reler a explicação e jogar de novo trocando de conceito."):"");
}
function explicar(){
  fetch("/api/explicar",{method:"POST",headers:{"content-type":"application/json"},
    body:JSON.stringify({conceito:conceitoAtual,idade:idade})})
  .then(function(r){return r.json()}).then(function(d){
    if(d.erro){document.getElementById("explicacao").textContent=d.erro;return}
    document.getElementById("palco").style.setProperty("--cor",d.cor);
    document.getElementById("faixa").textContent=d.area+" · camada "+d.faixa;
    document.getElementById("nome").textContent=d.nome;
    document.getElementById("explicacao").textContent=d.explicacao;
    document.getElementById("analogia").textContent=d.analogia;
    document.getElementById("exemplo").textContent=d.exemplo;
    document.getElementById("curiosidade").textContent=d.curiosidade;
    document.getElementById("atividade").textContent=d.atividade;
    acertos=0;respondidas=0;totalQuiz=d.quiz.length;placar();
    document.getElementById("quiz").innerHTML=d.quiz.map(function(q,qi){
      return '<div class="pergunta"><p>'+(qi+1)+". "+esc(q.pergunta)+'</p><div class="opcoes">'+
        q.opcoes.map(function(o,oi){
          return '<button class="opcao" data-q="'+qi+'" data-o="'+oi+'">'+esc(o)+"</button>"}).join("")+
        '</div><div class="retorno" id="retorno-'+qi+'"></div></div>'}).join("");
    document.querySelectorAll(".opcao").forEach(function(b){
      b.onclick=function(){
        var qi=Number(b.dataset.q),oi=Number(b.dataset.o),q=d.quiz[qi];
        var grupo=document.querySelectorAll('.opcao[data-q="'+qi+'"]');
        if(grupo[0].disabled)return;
        grupo.forEach(function(x){x.disabled=true;
          if(Number(x.dataset.o)===q.correta)x.classList.add("certa")});
        if(oi===q.correta)acertos++;else b.classList.add("errada");
        respondidas++;
        document.getElementById("retorno-"+qi).textContent=
          (oi===q.correta?"Isso aí! ":"Quase! ")+q.explicacao;
        placar()}});
  });
}
fetch("/api/demo").then(function(r){return r.json()}).then(function(d){
  desenharIdades();desenharGrade(d.catalogo.conceitos);explicar()});
</script></body></html>
"##;

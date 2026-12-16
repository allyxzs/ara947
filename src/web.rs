//! Página-objeto: véu de renda creme sobre uma multidão de silhuetas.
pub const PAGINA_HTML: &str = r#"<!doctype html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 947 — Privacidade Diferencial</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#f6efe3;color:#4a3f35;font-family:Georgia,serif}
main{max-width:1080px;margin:0 auto;padding:34px 22px 60px}
h1{margin:0;font-size:36px}.sub{font-style:italic;color:#8a7a68}
.aviso{font-family:ui-monospace,monospace;font-size:13px;color:#6d5c4a}
.palco{position:relative;margin-top:26px;border:2px solid #b09a7d;background:#efe4d0;overflow:hidden}
.multidao{display:flex;flex-wrap:wrap;gap:14px 22px;padding:34px 30px;justify-content:center}
.pessoa{text-align:center}.cabeca{width:34px;height:34px;border-radius:50%;background:#5d5044;margin:0 auto}
.ombros{width:56px;height:30px;border-radius:28px 28px 0 0;background:#7a6a58;margin:3px auto 0}
.pessoa.destaque .cabeca{background:#a33b3b}.pessoa.destaque .ombros{background:#c05a5a}
.veu{position:absolute;inset:0;pointer-events:none;transition:opacity .5s;
 background:
  radial-gradient(circle at 8px 8px, rgba(255,252,244,.95) 3px, transparent 4px) 0 0/26px 26px,
  radial-gradient(circle at 21px 21px, rgba(255,252,244,.8) 2px, transparent 3px) 0 0/26px 26px,
  linear-gradient(rgba(250,244,230,.55),rgba(250,244,230,.72));
 border-bottom:14px dotted #fffcf4}
.veu.levantado{opacity:0}
.controles{display:flex;gap:26px;flex-wrap:wrap;align-items:center;margin-top:24px}
button{font-family:inherit;font-size:17px;padding:11px 22px;cursor:pointer;background:#fffcf4;color:#4a3f35;border:2px solid #b09a7d}
input[type=range]{width:220px}
#veredito{margin-top:22px;background:#fffcf4;border:1px solid #b09a7d;padding:16px 20px;font-family:ui-monospace,monospace;font-size:14px;white-space:pre-wrap}
.rodape{color:#8a7a68;font-style:italic;margin-top:26px}
</style></head><body><main>
<h1>O Véu sobre a Multidão</h1>
<p class="sub">ARA 947 · Privacidade Diferencial — aprende-se do conjunto sem expor ninguém</p>
<p class="aviso">SIMULAÇÃO ROTULADA · 400 idades fictícias (40 silhuetas na página) · ruído de Laplace com seed fixa · modelo didático, não é DP auditada</p>
<div class="palco"><div class="multidao" id="multidao"></div><div class="veu" id="veu"></div></div>
<div class="controles">
<button id="alternar">Levantar o véu (ver a multidão)</button>
<label>ε da consulta de média: <b id="eps-valor">0.5</b><br>
<input type="range" id="eps" min="0.1" max="2" step="0.1" value="0.5"></label>
<button id="consultar">Consultar média com ruído</button>
</div>
<div id="veredito">Carregando a demo…</div>
<p class="rodape">A pessoa em vermelho pode sair da multidão que a média quase não muda — e o ruído esconde até essa migalha. Tudo roda só em 127.0.0.1:9470.</p>
</main>
<script>
const m=document.getElementById('multidao');
for(let i=0;i<40;i++){
  const d=document.createElement('div');d.className='pessoa'+(i===0?' destaque':'');
  d.innerHTML='<div class="cabeca"></div><div class="ombros"></div>';m.appendChild(d);
}
document.getElementById('alternar').onclick=function(){
  const v=document.getElementById('veu');v.classList.toggle('levantado');
  this.textContent=v.classList.contains('levantado')?'Baixar o véu':'Levantar o véu (ver a multidão)';
};
const eps=document.getElementById('eps');
eps.oninput=()=>document.getElementById('eps-valor').textContent=Number(eps.value).toFixed(1);
function mostrarDemo(d){
  document.getElementById('veredito').textContent=
   d.respostas.map(r=>r.tipo+': real '+r.valor_real.toFixed(2)+' → publicado '+r.valor_publicado.toFixed(2)+
     ' (ruído '+(r.ruido>=0?'+':'')+r.ruido.toFixed(2)+', ε='+r.epsilon+')').join('\n')+
   '\norçamento: gasto ε='+d.epsilon_gasto.toFixed(1)+' de '+d.epsilon_total.toFixed(1)+
   '\nconsulta extra recusada: '+d.recusada+
   '\nmédia com todos '+d.media_com_todos.toFixed(2)+' × sem uma pessoa '+d.media_sem_um.toFixed(2)+
   ' (diferença de '+d.diferenca_um_individuo.toFixed(2)+')';
}
fetch('/api/demo').then(r=>r.json()).then(mostrarDemo);
document.getElementById('consultar').onclick=async()=>{
  const r=await fetch('/api/consultar',{method:'POST',headers:{'Content-Type':'application/json'},
    body:JSON.stringify({tipo:'media',epsilon:Number(eps.value)})});
  const d=await r.json();
  document.getElementById('veredito').textContent=d.erro?('erro: '+d.erro):
   'média publicada com ruído: '+d.valor_publicado.toFixed(2)+' (ε='+d.epsilon+
   ', escala do ruído '+d.escala_ruido.toFixed(2)+')\n'+d.rotulo;
};
</script></body></html>
"#;

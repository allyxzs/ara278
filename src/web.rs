
use crate::json::{analisar_json,obj,num,Valor};
use crate::nucleo::{analisar,demo};
use std::io::{Read,Write};
use std::net::{TcpListener,TcpStream};
pub const PAGINA:&str=r#"<!doctype html><html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 278 · Startups &amp; Founders</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 12% 0,#7c3aed55,transparent),radial-gradient(800px 500px at 95% 100%,#0891b244,transparent),#080612;color:#f5f3ff}
main{max-width:1180px;margin:auto;padding:28px 20px 48px}header{display:flex;gap:18px;align-items:center;flex-wrap:wrap}
.logo{width:76px;height:76px;border-radius:22px;background:linear-gradient(135deg,#a855f7,#22d3ee);display:grid;place-items:center;font-size:30px;font-weight:800;color:#12071f}
h1{margin:0;font-size:clamp(28px,4vw,44px)}.sub{color:#c4b5fd;margin:6px 0 0}
nav{display:flex;gap:10px;flex-wrap:wrap;margin:24px 0}nav button{border:1px solid #a855f766;background:#ffffff12;color:#f5f3ff;padding:10px 18px;border-radius:999px;cursor:pointer;font-weight:700}
nav button.ativo{background:#a855f7;color:#12071f}.grade{display:grid;grid-template-columns:1.7fr 1fr;gap:18px}@media(max-width:820px){.grade{grid-template-columns:1fr}}
.painel,.card{background:#ffffff10;border:1px solid #a855f744;border-radius:26px;padding:22px;backdrop-filter:blur(10px)}
.pitch{display:flex;gap:16px;align-items:center;background:#ffffff0d;border-radius:18px;padding:16px;margin:12px 0}
.pos{width:44px;height:44px;border-radius:50%;background:#a855f7;color:#12071f;display:grid;place-items:center;font-weight:800;flex:none}
.nota{margin-left:auto;font-size:34px;font-weight:800;color:#22d3ee}.mut{color:#c4b5fd}.grande{font-size:52px;font-weight:800;color:#a855f7}
textarea{width:100%;min-height:150px;border-radius:18px;border:1px solid #a855f766;background:#12071f;color:#f5f3ff;padding:16px}
.acao{background:#22d3ee;border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;margin-top:12px}
pre{white-space:pre-wrap;background:#12071f;border-radius:18px;padding:18px;overflow:auto}
</style></head><body><main>
<header><div class="logo">278</div><div><h1>Startups &amp; Founders</h1>
<p class="sub">Rodada de pitches fictícia, mentorias e métricas de mentira — treino local, sem nuvem.</p></div></header>
<nav><button class="ativo">Pitches</button><button>Mentorias</button><button>Métricas</button><button>Fundadores</button></nav>
<p class="mut" id="aviso"></p>
<section class="grade"><div class="painel"><h2>Rodada ao vivo (fictícia)</h2><div id="rodada"></div></div>
<div><div class="card"><div class="grande" id="qtd">–</div>startups na rodada</div>
<div class="card" style="margin-top:18px"><div class="grande" id="melhor">–</div>maior nota de pitch</div></div></section>
<h2>Mentorias sugeridas</h2><section id="mentorias"></section>
<h2>Montar a sua rodada</h2><p class="mut">JSON com <code>startups</code> e <code>mentores</code>. Segredos são mascarados.</p>
<textarea id="entrada" aria-label="JSON da rodada"></textarea>
<button class="acao" id="analisar">Analisar rodada</button><pre id="saida"></pre></main><script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function render(r){
 document.getElementById('aviso').textContent=r.aviso;
 document.getElementById('qtd').textContent=r.resumo.startups;
 document.getElementById('melhor').textContent=r.resumo.melhor_nota;
 document.getElementById('rodada').innerHTML=r.rodada.map(p=>`<div class="pitch"><div class="pos">${p.ordem}</div><div><b>${esc(p.nome)}</b><br><span class="mut">${esc(p.setor)} · ${esc(p.estagio)} · pedido: ${esc(p.pedido)}</span></div><div class="nota">${p.nota_pitch}</div></div>`).join('');
 document.getElementById('mentorias').innerHTML=r.mentorias.map(m=>`<div class="card" style="margin-bottom:12px"><b>${esc(m.startup)} → ${esc(m.mentor||'—')}</b> · ${m.nota}/100<br><span class="mut">${m.motivos.map(esc).join(' · ')}</span></div>`).join('');
}
fetch('/api/demo').then(r=>r.json()).then(render);
document.querySelectorAll('nav button').forEach(b=>b.onclick=()=>{document.querySelectorAll('nav button').forEach(x=>x.classList.remove('ativo'));b.classList.add('ativo');});
document.getElementById('analisar').onclick=async()=>{
 const resp=await fetch('/api/rodada',{method:'POST',headers:{'Content-Type':'application/json'},body:document.getElementById('entrada').value});
 const r=await resp.json();document.getElementById('saida').textContent=JSON.stringify(r,null,2);if(resp.ok)render(r);};
</script></body></html>"#;
pub fn responder(metodo:&str,rota:&str,corpo:&str)->(u16,String,&'static str){
    match (metodo,rota){
        ("GET","/api/health")=>(200,obj(vec![("ok",Valor::Bool(true)),("agente",crate::json::texto("ara278")),("porta",num(2780.0))]).serializar(),"application/json; charset=utf-8"),
        ("GET","/api/demo")=>(200,demo().serializar(),"application/json; charset=utf-8"),
        ("GET","/")|("GET","/index.html")=>(200,PAGINA.to_string(),"text/html; charset=utf-8"),
        ("POST","/api/rodada")=>match analisar_json(corpo).and_then(|v|analisar(&v)){
            Ok(r)=>(200,r.serializar(),"application/json; charset=utf-8"),
            Err(e)=>(400,obj(vec![("erro",crate::json::texto(&e))]).serializar(),"application/json; charset=utf-8")},
        _=>(404,obj(vec![("erro",crate::json::texto("rota não encontrada"))]).serializar(),"application/json; charset=utf-8"),
    }
}
fn atender_fluxo(mut fluxo:TcpStream){
    let mut dados=Vec::new();let mut buf=[0u8;8192];
    let mut cabecalho_fim=None;let mut tamanho=0usize;
    loop{
        match fluxo.read(&mut buf){Ok(0)|Err(_)=>break,Ok(n)=>dados.extend_from_slice(&buf[..n])}
        if cabecalho_fim.is_none(){
            if let Some(pos)=dados.windows(4).position(|j|j==b"\r\n\r\n"){
                cabecalho_fim=Some(pos+4);
                let cab=String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines(){if let Some(v)=linha.strip_prefix("content-length:"){tamanho=v.trim().parse().unwrap_or(0);}}
            }
        }
        if let Some(fim)=cabecalho_fim{if dados.len()>=fim+tamanho{break}}
        if dados.len()>1_000_000{break}
    }
    let texto=String::from_utf8_lossy(&dados).to_string();
    let mut partes=texto.splitn(2,"\r\n\r\n");
    let cab=partes.next().unwrap_or("");let corpo=partes.next().unwrap_or("");
    let mut linha=cab.split_whitespace();
    let metodo=linha.next().unwrap_or("GET");let rota=linha.next().unwrap_or("/");
    let (codigo,resposta,tipo)=responder(metodo,rota,corpo);
    let status=match codigo{200=>"200 OK",400=>"400 Bad Request",_=>"404 Not Found"};
    let _=write!(fluxo,"HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",resposta.len(),resposta);
}
pub fn atender(ouvinte:TcpListener){
    for fluxo in ouvinte.incoming(){if let Ok(f)=fluxo{std::thread::spawn(move||atender_fluxo(f));}}
}
pub fn serve(porta:u16)->std::io::Result<()>{
    let ouvinte=TcpListener::bind(("127.0.0.1",porta))?;
    println!("ARA 278 em http://127.0.0.1:{porta} (Ctrl+C para sair)");
    atender(ouvinte);Ok(())
}

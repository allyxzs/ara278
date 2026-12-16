
// Núcleo do ARA 278: rodada de pitches fictícia, mentorias e métricas — offline.
use crate::json::{num,obj,texto,Valor};
use std::collections::BTreeMap;
pub const DATA_REF:&str="2026-12-16";
pub fn mascarar(s:&str)->String{
    let mut out=String::new();
    for palavra in s.split_whitespace(){
        let baixa=palavra.to_lowercase();
        if ["token=","senha=","segredo=","api_key="].iter().any(|p|baixa.starts_with(p)){
            out.push_str(&format!("{}=•••• ",palavra.split('=').next().unwrap_or("token")));
        }else if palavra.len()>=24&&palavra.chars().all(|c|c.is_ascii_alphanumeric()||c=='-'||c=='_'){
            out.push_str("•••• ");
        }else{out.push_str(palavra);out.push(' ');}
    }
    out.trim().to_string()
}
fn norm(s:&str)->String{
    s.to_lowercase().chars().map(|c|match c{'á'|'à'|'â'|'ã'=>'a','é'|'ê'=>'e','í'=>'i','ó'|'ô'|'õ'=>'o','ú'=>'u','ç'=>'c',c=>c}).collect()
}
fn tokens(s:&str)->Vec<String>{
    norm(s).split(|c:char|!c.is_alphanumeric()).filter(|t|t.len()>2).map(|t|t.to_string()).collect()
}
fn campo(v:&Valor,chave:&str)->String{
    match v.get(chave){Some(Valor::Texto(s))=>mascarar(s),_=>String::new()}
}
fn numero(v:&Valor,chave:&str)->f64{v.get(chave).map(|x|x.num()).unwrap_or(0.0).max(0.0)}
#[derive(Clone)]
struct Startup{nome:String,setor:String,estagio:String,clientes:f64,crescimento:f64,receita:f64,pedido:String,oferta:String}
#[derive(Clone)]
struct Mentor{nome:String,especialidades:Vec<String>,estagios:Vec<String>,horas:f64}
fn nota_pitch(s:&Startup)->(i64,Vec<String>){
    let clientes=((s.clientes/20.0) as i64).min(30);
    let cresc=((s.crescimento/2.0) as i64).min(30);
    let receita=((s.receita/2000.0) as i64).min(25);
    let clareza=if !s.pedido.is_empty()&&!s.oferta.is_empty(){15}else if !s.pedido.is_empty()||!s.oferta.is_empty(){7}else{0};
    (clientes+cresc+receita+clareza,
     vec![format!("tração {clientes}/30"),format!("crescimento {cresc}/30"),format!("receita fictícia {receita}/25"),format!("pedido/oferta claros {clareza}/15")])
}
fn nota_mentoria(s:&Startup,m:&Mentor)->(i64,Vec<String>){
    let alvo=tokens(&format!("{} {} {}",s.pedido,s.setor,s.oferta));
    let mut pontos=0;let mut motivos=Vec::new();
    for esp in &m.especialidades{
        let comuns=tokens(esp).iter().filter(|t|alvo.contains(t)).count();
        if comuns>0{pontos+=(comuns as i64*20).min(60);motivos.push(format!("especialidade: {esp}"));}
    }
    pontos=pontos.min(60);
    if m.estagios.iter().any(|e|norm(e)==norm(&s.estagio)){pontos+=25;motivos.push(format!("já mentora estágio {}",s.estagio));}
    if m.horas>=4.0{pontos+=15;motivos.push(format!("{}h/mês disponíveis",m.horas as i64));}
    (pontos.min(100),motivos)
}
pub fn analisar(dados:&Valor)->Result<Valor,String>{
    let startups_json=dados.get("startups").map(|v|v.lista()).unwrap_or(&[]);
    let mentores_json=dados.get("mentores").map(|v|v.lista()).unwrap_or(&[]);
    if startups_json.is_empty(){return Err("informe ao menos 1 startup em 'startups'".into())}
    let mut startups=Vec::new();
    for s in startups_json{
        let nome=campo(s,"nome");if nome.is_empty(){return Err("cada startup precisa de um nome".into())}
        startups.push(Startup{nome,setor:campo(s,"setor"),estagio:campo(s,"estagio"),
            clientes:numero(s,"clientes"),crescimento:numero(s,"crescimento_pct"),receita:numero(s,"receita_mensal"),
            pedido:campo(s,"pedido"),oferta:campo(s,"oferta")});
    }
    let mut mentores=Vec::new();
    for m in mentores_json{
        let lista=|chave:&str|m.get(chave).map(|v|v.lista().iter().map(|x|mascarar(x.texto())).collect()).unwrap_or_default();
        mentores.push(Mentor{nome:campo(m,"nome"),especialidades:lista("especialidades"),estagios:lista("estagios"),horas:numero(m,"horas_mes")});
    }
    let mut ranking:Vec<(i64,Startup,Vec<String>)>=startups.iter().map(|s|{let(n,m)=nota_pitch(s);(n,s.clone(),m)}).collect();
    ranking.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.nome.cmp(&b.1.nome)));
    let rodada:Vec<Valor>=ranking.iter().enumerate().map(|(i,(nota,s,motivos))|obj(vec![
        ("ordem",num((i+1)as f64)),("nome",texto(&s.nome)),("setor",texto(&s.setor)),("estagio",texto(&s.estagio)),
        ("nota_pitch",num(*nota as f64)),("detalhes",Valor::Lista(motivos.iter().map(|m|texto(m)).collect())),
        ("clientes",num(s.clientes)),("crescimento_pct",num(s.crescimento)),("receita_mensal_ficticia",num(s.receita)),
        ("pedido",texto(&s.pedido)),("oferta",texto(&s.oferta)),("tempo_min",num(8.0)),
    ])).collect();
    let mut carga:BTreeMap<String,i64>=BTreeMap::new();
    let mut mentorias=Vec::new();
    for s in &startups{
        let melhor=mentores.iter().map(|m|(nota_mentoria(s,m),m)).max_by(|a,b|a.0.0.cmp(&b.0.0).then(b.1.nome.cmp(&a.1.nome)));
        match melhor{
            Some(((nota,motivos),m))=>{
                *carga.entry(m.nome.clone()).or_insert(0)+=1;
                mentorias.push(obj(vec![("startup",texto(&s.nome)),("mentor",texto(&m.nome)),
                    ("nota",num(nota as f64)),("motivos",Valor::Lista(motivos.iter().map(|x|texto(x)).collect()))]));
            }
            None=>mentorias.push(obj(vec![("startup",texto(&s.nome)),("mentor",Valor::Nulo),("nota",num(0.0)),
                ("motivos",Valor::Lista(vec![texto("sem mentores cadastrados")]))])),
        }
    }
    let mut alertas=Vec::new();
    for (mentor,qtd) in &carga{if *qtd>3{alertas.push(format!("{mentor} ficou com {qtd} startups: redistribua a mentoria."));}}
    for s in &startups{if s.pedido.is_empty(){alertas.push(format!("{}: pitch sem pedido claro.",s.nome));}}
    let total_clientes:f64=startups.iter().map(|s|s.clientes).sum();
    let total_receita:f64=startups.iter().map(|s|s.receita).sum();
    Ok(obj(vec![
        ("agente",texto("ara278")),("data_referencia",texto(DATA_REF)),
        ("aviso",texto("Rodada e métricas fictícias para treino de pitch e mentoria. Não é recomendação de investimento.")),
        ("rodada",Valor::Lista(rodada)),("mentorias",Valor::Lista(mentorias)),
        ("resumo",obj(vec![("startups",num(startups.len() as f64)),("mentores",num(mentores.len() as f64)),
            ("melhor_nota",num(ranking.first().map(|r|r.0).unwrap_or(0) as f64)),
            ("clientes_ficticios",num(total_clientes)),("receita_mensal_ficticia",num(total_receita)),
            ("tempo_total_min",num((startups.len()*8) as f64))])),
        ("alertas",Valor::Lista(alertas.iter().map(|a|texto(a)).collect())),
    ]))
}
pub fn demo_dados()->Valor{
    crate::json::analisar_json(r#"{"startups":[
      {"nome":"Aula Viva","setor":"edtech","estagio":"seed","clientes":1250,"crescimento_pct":12,"receita_mensal":61000,"pedido":"parcerias com escolas e educação","oferta":"conteúdo para turmas"},
      {"nome":"Lume Saúde","setor":"healthtech","estagio":"seed","clientes":820,"crescimento_pct":18,"receita_mensal":42000,"pedido":"vendas B2B para clínicas","oferta":"piloto gratuito"},
      {"nome":"Rota Fácil","setor":"logística","estagio":"pré-seed","clientes":460,"crescimento_pct":24,"receita_mensal":18500,"pedido":"precificação de rotas","oferta":"dados de entregas"},
      {"nome":"VerdePay","setor":"fintech","estagio":"pré-seed","clientes":310,"crescimento_pct":31,"receita_mensal":9800,"pedido":"regulação e risco","oferta":"API de pagamentos"}],
     "mentores":[
      {"nome":"Sofia Prado","especialidades":["parcerias educação","escolas"],"estagios":["seed"],"horas_mes":6},
      {"nome":"Marina Sales","especialidades":["vendas B2B"],"estagios":["seed","pré-seed"],"horas_mes":8},
      {"nome":"Paulo Rota","especialidades":["precificação","logística"],"estagios":["pré-seed"],"horas_mes":4},
      {"nome":"Rafael Norma","especialidades":["regulação","risco"],"estagios":["pré-seed","seed"],"horas_mes":5}]}"#).unwrap()
}
pub fn demo()->Valor{analisar(&demo_dados()).unwrap()}
pub fn formatar(r:&Valor)->String{
    let resumo=r.get("resumo").cloned().unwrap_or(Valor::Nulo);
    let mut s=format!("ARA 278 · Startups & Founders — rodada fictícia offline\nData de referência: {} · {} startups · {} mentores · {} min de rodada\n{}\n\nOrdem dos pitches:\n",
        DATA_REF,resumo.get("startups").map(|v|v.num()).unwrap_or(0.0) as i64,
        resumo.get("mentores").map(|v|v.num()).unwrap_or(0.0) as i64,
        resumo.get("tempo_total_min").map(|v|v.num()).unwrap_or(0.0) as i64,
        r.get("aviso").map(|v|v.texto()).unwrap_or(""));
    for p in r.get("rodada").map(|v|v.lista()).unwrap_or(&[]){
        s+=&format!("  {}. {} ({}, {}) — {}/100 · clientes fictícios {} · crescimento {}% · receita fictícia R$ {}\n     pedido: {} · oferta: {}\n",
            p.get("ordem").map(|v|v.num()).unwrap_or(0.0) as i64,p.get("nome").map(|v|v.texto()).unwrap_or(""),
            p.get("setor").map(|v|v.texto()).unwrap_or(""),p.get("estagio").map(|v|v.texto()).unwrap_or(""),
            p.get("nota_pitch").map(|v|v.num()).unwrap_or(0.0) as i64,
            p.get("clientes").map(|v|v.num()).unwrap_or(0.0) as i64,
            p.get("crescimento_pct").map(|v|v.num()).unwrap_or(0.0) as i64,
            p.get("receita_mensal_ficticia").map(|v|v.num()).unwrap_or(0.0) as i64,
            p.get("pedido").map(|v|v.texto()).unwrap_or(""),p.get("oferta").map(|v|v.texto()).unwrap_or(""));
    }
    s+="\nMentorias sugeridas:\n";
    for m in r.get("mentorias").map(|v|v.lista()).unwrap_or(&[]){
        let motivos:Vec<&str>=m.get("motivos").map(|v|v.lista().iter().map(|x|x.texto()).collect()).unwrap_or_default();
        s+=&format!("  - {} → {} ({}/100): {}\n",m.get("startup").map(|v|v.texto()).unwrap_or(""),
            m.get("mentor").map(|v|v.texto()).unwrap_or("—"),
            m.get("nota").map(|v|v.num()).unwrap_or(0.0) as i64,motivos.join("; "));
    }
    s
}
pub fn grafico_svg(r:&Valor)->String{
    let rodada=r.get("rodada").map(|v|v.lista()).unwrap_or(&[]);
    let mut barras=String::new();
    for (i,p) in rodada.iter().enumerate(){
        let nota=p.get("nota_pitch").map(|v|v.num()).unwrap_or(0.0);
        let y=92+i*64;let larg=(560.0*nota/100.0) as i64;
        let cor=if i%2==0{"#a855f7"}else{"#22d3ee"};
        barras+=&format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"17\" fill=\"#f5f3ff\">{}</text><rect x=\"40\" y=\"{}\" width=\"560\" height=\"20\" rx=\"10\" fill=\"#2e1065\"/><rect x=\"40\" y=\"{}\" width=\"{}\" height=\"20\" rx=\"10\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"16\" fill=\"#22d3ee\">{}</text>",
            y+22,p.get("nome").map(|v|v.texto()).unwrap_or(""),y+32,y+32,larg,cor,52+larg,y+48,nota as i64);
    }
    let altura=140+rodada.len()*64;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{altura}\" viewBox=\"0 0 760 {altura}\"><rect width=\"100%\" height=\"100%\" rx=\"24\" fill=\"#080612\"/><text x=\"40\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"700\" fill=\"#ffffff\">Notas da rodada de pitches</text><text x=\"40\" y=\"78\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#c4b5fd\">métricas fictícias · demo do ARA 278</text>{barras}</svg>\n")
}

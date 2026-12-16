
use ara278::json::analisar_json;
use ara278::nucleo::{analisar,demo,formatar,grafico_svg,mascarar};
use ara278::web::{atender,responder};
use std::io::{Read,Write};
use std::net::{TcpListener,TcpStream};
#[test] fn demo_deterministica_e_ranking(){
    assert_eq!(demo().serializar(),demo().serializar());
    let r=demo();let rodada=r.get("rodada").unwrap().lista();
    assert_eq!(rodada.len(),4);
    assert_eq!(rodada[0].get("nome").unwrap().texto(),"Aula Viva");
    assert_eq!(rodada[0].get("nota_pitch").unwrap().num(),76.0);
    assert!(formatar(&r).contains("Não é recomendação de investimento"));
}
#[test] fn mentoria_casa_especialidade(){
    let r=demo();let m=r.get("mentorias").unwrap().lista();
    let verde=m.iter().find(|x|x.get("startup").unwrap().texto()=="VerdePay").unwrap();
    assert_eq!(verde.get("mentor").unwrap().texto(),"Rafael Norma");
    assert!(verde.get("nota").unwrap().num()>=80.0);
}
#[test] fn mascara_segredo(){
    assert!(!mascarar("token=abc123segredo fim").contains("abc123segredo"));
    let dados=analisar_json(r#"{"startups":[{"nome":"X token=abc123segredo","setor":"saas","estagio":"seed","pedido":"vendas","oferta":"piloto"}],"mentores":[]}"#).unwrap();
    assert!(!analisar(&dados).unwrap().serializar().contains("abc123segredo"));
}
#[test] fn exige_startup(){ assert!(analisar(&analisar_json("{}").unwrap()).is_err()); }
#[test] fn grafico_deterministico(){
    assert_eq!(grafico_svg(&demo()),grafico_svg(&demo()));
    assert!(grafico_svg(&demo()).contains("Aula Viva"));
}
#[test] fn rotas_health_demo_post_pagina(){
    assert!(responder("GET","/api/health","").1.contains("\"porta\":2780"));
    assert!(responder("GET","/api/demo","").1.contains("ara278"));
    assert!(responder("GET","/","").1.contains("Rodada ao vivo"));
    let corpo=r#"{"startups":[{"nome":"X","setor":"saas","estagio":"seed","clientes":100,"crescimento_pct":10,"receita_mensal":5000,"pedido":"vendas","oferta":"piloto"}],"mentores":[]}"#;
    assert_eq!(responder("POST","/api/rodada",corpo).0,200);
    assert_eq!(responder("POST","/api/rodada","{quebrado").0,400);
}
#[test] fn servidor_socket_local(){
    let ouvinte=TcpListener::bind("127.0.0.1:0").unwrap();
    let porta=ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move||atender(ouvinte));
    let mut fluxo=TcpStream::connect(("127.0.0.1",porta)).unwrap();
    fluxo.write_all(b"GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").unwrap();
    let mut resp=String::new();fluxo.read_to_string(&mut resp).unwrap();
    assert!(resp.contains("200 OK")&&resp.contains("ara278"));
}

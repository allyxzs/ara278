
use ara278::json::analisar_json;
use ara278::nucleo::{analisar,demo,formatar,grafico_svg};
use std::process::ExitCode;
fn main()->ExitCode{
    let args:Vec<String>=std::env::args().skip(1).collect();
    let cmd=args.first().map(|s|s.as_str()).unwrap_or("ajuda");
    let resultado:Result<(),String>=match cmd{
        "--version"=>{println!("ara278 {}",env!("CARGO_PKG_VERSION"));Ok(())}
        "demo"=>{print!("{}",formatar(&demo()));Ok(())}
        "analisar"=>match args.get(1){
            Some(caminho)=>std::fs::read_to_string(caminho).map_err(|e|e.to_string())
                .and_then(|t|analisar_json(&t)).and_then(|v|analisar(&v))
                .map(|r|print!("{}",formatar(&r))),
            None=>Err("uso: ara278 analisar <arquivo.json>".into())},
        "grafico"=>{let destino=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(destino,grafico_svg(&demo())).map(|_|println!("gráfico escrito em {destino}")).map_err(|e|e.to_string())}
        "serve"=>{let porta=args.windows(2).find(|j|j[0]=="--port").and_then(|j|j[1].parse().ok()).unwrap_or(2780);
            ara278::web::serve(porta).map_err(|e|e.to_string())}
        "ajuda"|"-h"|"--help"=>{println!("ARA 278 · Startups & Founders\nUso: ara278 demo | analisar <arquivo.json> | grafico [saida.svg] | serve [--port N] | --version");Ok(())}
        outro=>Err(format!("comando desconhecido: {outro}")),
    };
    match resultado{Ok(())=>ExitCode::SUCCESS,Err(e)=>{eprintln!("erro: {e}");ExitCode::FAILURE}}
}

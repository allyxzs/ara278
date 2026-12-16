
// JSON mínimo (só std): parser e serializador suficientes para a entrada do agente.
#[derive(Clone,Debug,PartialEq)]
pub enum Valor{ Nulo, Bool(bool), Num(f64), Texto(String), Lista(Vec<Valor>), Objeto(Vec<(String,Valor)>) }
impl Valor{
    pub fn get(&self,chave:&str)->Option<&Valor>{
        if let Valor::Objeto(pares)=self{pares.iter().find(|(k,_)|k==chave).map(|(_,v)|v)}else{None}
    }
    pub fn texto(&self)->&str{ if let Valor::Texto(s)=self{s}else{""} }
    pub fn num(&self)->f64{ if let Valor::Num(n)=self{*n}else{0.0} }
    pub fn lista(&self)->&[Valor]{ if let Valor::Lista(l)=self{l}else{&[]} }
    pub fn serializar(&self)->String{
        match self{
            Valor::Nulo=>"null".into(),
            Valor::Bool(b)=>b.to_string(),
            Valor::Num(n)=>if n.fract()==0.0{format!("{}",*n as i64)}else{format!("{n}")},
            Valor::Texto(s)=>format!("\"{}\"",escapar(s)),
            Valor::Lista(l)=>format!("[{}]",l.iter().map(|v|v.serializar()).collect::<Vec<_>>().join(",")),
            Valor::Objeto(p)=>format!("{{{}}}",p.iter().map(|(k,v)|format!("\"{}\":{}",escapar(k),v.serializar())).collect::<Vec<_>>().join(",")),
        }
    }
}
pub fn escapar(s:&str)->String{
    let mut out=String::new();
    for c in s.chars(){match c{'"'=>out.push_str("\\\""),'\\'=>out.push_str("\\\\"),'\n'=>out.push_str("\\n"),'\r'=>out.push_str("\\r"),'\t'=>out.push_str("\\t"),c if (c as u32)<0x20=>out.push_str(&format!("\\u{:04x}",c as u32)),c=>out.push(c)}}
    out
}
pub fn texto(s:&str)->Valor{Valor::Texto(s.to_string())}
pub fn num(n:f64)->Valor{Valor::Num(n)}
pub fn obj(pares:Vec<(&str,Valor)>)->Valor{Valor::Objeto(pares.into_iter().map(|(k,v)|(k.to_string(),v)).collect())}
struct Parser<'a>{b:&'a [u8],i:usize}
pub fn analisar_json(s:&str)->Result<Valor,String>{
    let mut p=Parser{b:s.as_bytes(),i:0};p.espacos();let v=p.valor()?;p.espacos();
    if p.i!=p.b.len(){return Err("conteúdo extra após o JSON".into())}Ok(v)
}
impl<'a> Parser<'a>{
    fn espacos(&mut self){while self.i<self.b.len()&&matches!(self.b[self.i],b' '|b'\n'|b'\r'|b'\t'){self.i+=1}}
    fn valor(&mut self)->Result<Valor,String>{
        self.espacos();if self.i>=self.b.len(){return Err("JSON vazio".into())}
        match self.b[self.i]{b'{'=>self.objeto(),b'['=>self.lista(),b'"'=>Ok(Valor::Texto(self.cadeia()?)),
            b't'=>self.literal("true",Valor::Bool(true)),b'f'=>self.literal("false",Valor::Bool(false)),
            b'n'=>self.literal("null",Valor::Nulo),_=>self.numero()}
    }
    fn literal(&mut self,lit:&str,v:Valor)->Result<Valor,String>{
        if self.b[self.i..].starts_with(lit.as_bytes()){self.i+=lit.len();Ok(v)}else{Err(format!("literal inválido, esperado {lit}"))}
    }
    fn numero(&mut self)->Result<Valor,String>{
        let ini=self.i;
        while self.i<self.b.len()&&matches!(self.b[self.i],b'0'..=b'9'|b'-'|b'+'|b'.'|b'e'|b'E'){self.i+=1}
        std::str::from_utf8(&self.b[ini..self.i]).unwrap_or("").parse::<f64>().map(Valor::Num).map_err(|_|"número inválido".to_string())
    }
    fn cadeia(&mut self)->Result<String,String>{
        self.i+=1;let mut out=String::new();
        while self.i<self.b.len(){
            match self.b[self.i]{
                b'"'=>{self.i+=1;return Ok(out)}
                b'\\'=>{self.i+=1;if self.i>=self.b.len(){break}
                    match self.b[self.i]{b'n'=>out.push('\n'),b't'=>out.push('\t'),b'r'=>out.push('\r'),
                        b'u'=>{let hex=std::str::from_utf8(&self.b[self.i+1..(self.i+5).min(self.b.len())]).unwrap_or("0");
                               let cod=u32::from_str_radix(hex,16).unwrap_or(0xfffd);
                               out.push(char::from_u32(cod).unwrap_or('\u{fffd}'));self.i+=4;}
                        c=>out.push(c as char)}
                    self.i+=1;}
                _=>{let resto=std::str::from_utf8(&self.b[self.i..]).map_err(|_|"UTF-8 inválido")?;
                     let c=resto.chars().next().unwrap();out.push(c);self.i+=c.len_utf8();}
            }
        }
        Err("cadeia não terminada".into())
    }
    fn lista(&mut self)->Result<Valor,String>{
        self.i+=1;let mut itens=Vec::new();self.espacos();
        if self.i<self.b.len()&&self.b[self.i]==b']'{self.i+=1;return Ok(Valor::Lista(itens))}
        loop{itens.push(self.valor()?);self.espacos();
            match self.b.get(self.i){Some(b',')=>self.i+=1,Some(b']')=>{self.i+=1;return Ok(Valor::Lista(itens))},_=>return Err("esperado ',' ou ']'".into())}}
    }
    fn objeto(&mut self)->Result<Valor,String>{
        self.i+=1;let mut pares=Vec::new();self.espacos();
        if self.i<self.b.len()&&self.b[self.i]==b'}'{self.i+=1;return Ok(Valor::Objeto(pares))}
        loop{self.espacos();if self.b.get(self.i)!=Some(&b'"'){return Err("chave deve ser texto".into())}
            let chave=self.cadeia()?;self.espacos();
            if self.b.get(self.i)!=Some(&b':'){return Err("esperado ':'".into())}self.i+=1;
            let v=self.valor()?;pares.push((chave,v));self.espacos();
            match self.b.get(self.i){Some(b',')=>self.i+=1,Some(b'}')=>{self.i+=1;return Ok(Valor::Objeto(pares))},_=>return Err("esperado ',' ou '}'".into())}}
    }
}

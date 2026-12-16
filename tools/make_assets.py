#!/usr/bin/env python3
"""Gera logo.svg, print.png e demo.gif (PIL) refletindo a UI do ARA 278."""
import os
from PIL import Image, ImageDraw, ImageFont
RAIZ=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ASSETS=os.path.join(RAIZ,"assets");os.makedirs(ASSETS,exist_ok=True)
BG=(8, 6, 18);PANEL=(16, 12, 34);ACC=(168, 85, 247);ACC2=(34, 211, 238);TXT=(244,248,247);MUT=(170,185,182)
def fonte(t,b=False):
    return ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",t)
def rr(d,box,r,fill,outline=None,width=1):d.rounded_rectangle(box,radius=r,fill=fill,outline=outline,width=width)
def tela(progresso=1.0,destaque=0):
    im=Image.new("RGB",(1200,750),BG);d=ImageDraw.Draw(im,"RGBA")
    for i in range(26):
        d.ellipse([-180+i*7,-220+i*5,420+i*7,300+i*5],fill=ACC+(3,))
        d.ellipse([820-i*5,430-i*4,1330-i*5,900-i*4],fill=ACC2+(3,))
    rr(d,[36,30,1164,720],30,PANEL+(235,),ACC+(90,),2)
    rr(d,[64,56,150,142],22,ACC);d.text((80,76),"278",font=fonte(38,True),fill=(8,18,18))
    d.text((172,58),"Startups & Founders",font=fonte(37,True),fill=TXT)
    d.text((174,108),"pitches fictícios · mentorias · métricas de mentira",font=fonte(20),fill=MUT)
    x=64
    for i,p in enumerate(['Pitches', 'Mentorias', 'Métricas', 'Fundadores']):
        larg=36+len(p)*11;rr(d,[x,162,x+larg,202],20,ACC if i==destaque else (255,255,255,18),ACC+(120,))
        d.text((x+18,172),p,font=fonte(17,True),fill=(8,18,18) if i==destaque else TXT);x+=larg+14
    cards=[('Aula Viva · 76', 'edtech · seed'), ('Lume Saúde · 75', 'healthtech · seed'), ('Rota Fácil · 59', 'logística · pré-seed'), ('VerdePay · 49', 'fintech · pré-seed'), ('4', 'startups na\\nrodada fictícia'), ('76', 'maior nota\\nde pitch')];layout="palco"
    if layout=="vitrine":
        pos=[(64,232),(402,232),(740,232),(64,466),(402,466),(740,466)]
        for i,(big,lab) in enumerate(cards):
            x,y=pos[i];rr(d,[x,y,x+318,y+204],24,(255,255,255,16),ACC+(80,) if i%2==0 else ACC2+(100,),2)
            rr(d,[x,y,x+318,y+14],7,ACC if i%2==0 else ACC2)
            d.text((x+24,y+36),str(big),font=fonte(42,True),fill=ACC if i%2==0 else ACC2)
            for j,l in enumerate(lab.split("\n")):d.text((x+24,y+100+j*29),l,font=fonte(19),fill=TXT)
    elif layout=="palco":
        rr(d,[64,232,760,690],26,(255,255,255,14),ACC+(110,),2)
        d.text((92,256),"RODADA DE PITCHES (FICTÍCIA)",font=fonte(18,True),fill=ACC2)
        for i,(big,lab) in enumerate(cards[:4]):
            y=304+i*92;rr(d,[92,y,732,y+72],18,(255,255,255,14))
            d.ellipse([112,y+15,154,y+57],fill=ACC if i==destaque%4 else ACC2)
            d.text((126,y+23),str(i+1),font=fonte(20,True),fill=(10,8,20))
            d.text((174,y+12),str(big),font=fonte(24,True),fill=TXT);d.text((174,y+44),lab,font=fonte(16),fill=MUT)
        for i,(big,lab) in enumerate(cards[4:]):
            y=232+i*238;rr(d,[792,y,1136,y+214],26,(255,255,255,16),ACC2+(110,),2)
            d.text((820,y+28),str(big),font=fonte(50,True),fill=ACC)
            for j,l in enumerate(lab.split("\n")):d.text((820,y+102+j*30),l,font=fonte(20),fill=TXT)
    elif layout=="manuscrito":
        rr(d,[64,232,700,690],18,(245,248,252,255))
        d.text((96,258),"MANUSCRITO EM REVISÃO ABERTA",font=fonte(17,True),fill=(18,42,72))
        for i in range(9):
            y=306+i*38;d.rounded_rectangle([96,y,96+int((520-(i%3)*90)*progresso),y+13],radius=6,fill=(150,175,205))
        d.text((96,658),"dados · método · ética · conflitos",font=fonte(17,True),fill=(18,42,72))
        for i,(big,lab) in enumerate(cards):
            y=232+i*116;rr(d,[732,y,1136,y+96],20,(255,255,255,16),ACC+(100,),2)
            d.text((758,y+14),str(big),font=fonte(33,True),fill=ACC);d.text((758,y+58),lab,font=fonte(17),fill=TXT)
    else:
        for i in range(40):d.line([64+i*27,232,64+i*27,690],fill=(255,255,255,12))
        for i,(big,lab) in enumerate(cards):
            x=64+(i%3)*356;y=232+(i//3)*238
            rr(d,[x,y,x+324,y+210],10,(250,248,232,255),ACC+(170,),3)
            d.ellipse([x+148,y-12,x+176,y+16],fill=ACC2)
            d.text((x+26,y+32),str(big),font=fonte(35,True),fill=(24,54,38))
            for j,l in enumerate(lab.split("\n")):d.text((x+26,y+92+j*30),l,font=fonte(19),fill=(52,74,60))
    rr(d,[64,700,1136,712],6,(255,255,255,28));rr(d,[64,700,64+int(1072*progresso),712],6,ACC)
    return im
def main():
    tela(1.0,0).save(os.path.join(ASSETS,"print.png"))
    frames=[tela((i+1)/12,i%4) for i in range(12)]
    frames[0].save(os.path.join(ASSETS,"demo.gif"),save_all=True,append_images=frames[1:],duration=220,loop=0)
    acc="#%02x%02x%02x"%ACC;acc2="#%02x%02x%02x"%ACC2;bg="#%02x%02x%02x"%BG
    logo=f'<svg xmlns="http://www.w3.org/2000/svg" width="240" height="240" viewBox="0 0 240 240"><rect width="240" height="240" rx="48" fill="{bg}"/><circle cx="82" cy="88" r="38" fill="{acc}"/><circle cx="158" cy="88" r="38" fill="{acc2}" opacity=".88"/><path d="M52 178 Q120 118 188 178" stroke="{acc}" stroke-width="16" fill="none" stroke-linecap="round"/><text x="120" y="222" text-anchor="middle" font-family="sans-serif" font-size="30" font-weight="700" fill="#f4f8f7">278</text></svg>\n'
    open(os.path.join(ASSETS,"logo.svg"),"w",encoding="utf-8").write(logo)
    print("assets gerados: logo.svg print.png demo.gif")
if __name__=="__main__":main()

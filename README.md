# ARA 278 · Startups & Founders

![Demo do ARA 278](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 278">

> **Pitch treinado, mentoria casada, métrica sem ilusão.**

Agente local para comunidades de fundadores: organiza uma rodada de pitches (fictícia na demo), pontua cada pitch por tração, crescimento, receita e clareza do pedido, e sugere a mentoria certa para cada startup — tudo offline, sem mandar deck de ninguém para a nuvem.

![Print da interface](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## O que faz

- **Rodada de pitches** ordenada por nota, com tempo de palco e detalhes de cada critério.
- **Mentorias** casadas por especialidade, estágio e horas disponíveis, com motivos.
- **Métricas fictícias** na demo (clientes, crescimento, receita) para treinar a conversa sem expor números reais.
- Comando principal: `./bin/ara278 analisar exemplo/rodada.json`.

## Exemplo conferido (demo determinística offline)

```text
ARA 278 · Startups & Founders — rodada fictícia offline
Data de referência: 2026-12-16 · 4 startups · 4 mentores · 32 min de rodada
Rodada e métricas fictícias para treino de pitch e mentoria. Não é recomendação de investimento.

Ordem dos pitches:
  1. Aula Viva (edtech, seed) — 76/100 · clientes fictícios 1250 · crescimento 12% · receita fictícia R$ 61000
     pedido: parcerias com escolas e educação · oferta: conteúdo para turmas
  2. Lume Saúde (healthtech, seed) — 75/100 · clientes fictícios 820 · crescimento 18% · receita fictícia R$ 42000
     pedido: vendas B2B para clínicas · oferta: piloto gratuito
  3. Rota Fácil (logística, pré-seed) — 59/100 · clientes fictícios 460 · crescimento 24% · receita fictícia R$ 18500
     pedido: precificação de rotas · oferta: dados de entregas
  4. VerdePay (fintech, pré-seed) — 49/100 · clientes fictícios 310 · crescimento 31% · receita fictícia R$ 9800
     pedido: regulação e risco · oferta: API de pagamentos

Mentorias sugeridas:
  - Aula Viva → Sofia Prado (100/100): especialidade: parcerias educação; especialidade: escolas; já mentora estágio seed; 6h/mês disponíveis
  - Lume Saúde → Marina Sales (80/100): especialidade: vendas B2B; já mentora estágio seed; 8h/mês disponíveis
  - Rota Fácil → Paulo Rota (80/100): especialidade: precificação; especialidade: logística; já mentora estágio pré-seed; 4h/mês disponíveis
  - VerdePay → Rafael Norma (80/100): especialidade: regulação; especialidade: risco; já mentora estágio pré-seed; 5h/mês disponíveis
```

## Como rodar

Só biblioteca padrão da linguagem, zero dependências de rede.

```sh
./bin/ara278 demo
./bin/ara278 --version
./bin/ara278 serve        # http://127.0.0.1:2780
make test
make check
```

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara278","porta":2780}`
- `GET /api/demo` → resultado completo da demo em JSON
- `POST /api/rodada` → analisa o JSON enviado no corpo e devolve o resultado

## Privacidade

Local e privado: servidor só em `127.0.0.1:2780`, sem CDN, sem telemetria e sem rede externa. Comunicação externa só aconteceria com endereço ou credencial que o próprio usuário indicasse — por padrão tudo é análise/simulação local determinística offline. Segredos ou tokens na entrada são mascarados na saída e nunca ecoados por inteiro. Dados de exemplo são fictícios.

## Ressalva

A rodada e as métricas da demo são fictícias, para treino de pitch e mentoria. **Não é recomendação de investimento** nem avaliação de empresa real.

## Testes

`make check` roda a suíte, regenera o gráfico em temporário e confere byte a byte com `assets/grafico.svg`, além da demo e do comando principal no exemplo.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).

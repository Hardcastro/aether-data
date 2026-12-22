# AEther Data

Portfólio interativo de Gabriel Barreto, feito em Rust com Axum e Leptos. O site apresenta a proposta da AEther Data e oferece áreas para análises e dashboards, automações e IA, e uma página sobre o autor e o projeto.

A versão atual prepara a estrutura visual e a navegação para receber conteúdo. Não inclui projetos, demonstrações ou links de projetos.

## Executar localmente

Requisitos: Rust estável e Cargo.

```powershell
cargo run --locked
```

Abra <http://127.0.0.1:3001>.

## Estrutura

- `src/main.rs`: servidor Axum e páginas renderizadas com Leptos.
- `data/navegacao.json`: nomes e rotas das áreas do portfólio.
- `public/css/site.css`: identidade visual, glassmorphism e layout responsivo.
- `public/js`: busca de áreas, efeitos de interação e partículas; a cena usa o módulo WebAssembly em `particulas.wasm`.
- `particles`: fonte Rust do módulo WebAssembly.

O servidor requer uma hospedagem compatível com processos Rust/Axum.

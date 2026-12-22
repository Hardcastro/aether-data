use axum::{http::{StatusCode, Uri}, response::Html, routing::get, Router};
use leptos::prelude::*;
use leptos::tachys::view::RenderHtml;
use serde::Deserialize;
use tower_http::services::ServeDir;

fn renderizar<V: RenderHtml>(f: impl FnOnce() -> V) -> String {
    f().to_html()
}

#[derive(Deserialize)]
struct LinkNavegacao { nome: String, url: String }

fn cabecalho() -> impl IntoView {
    let links: Vec<LinkNavegacao> = serde_json::from_str(include_str!("../data/navegacao.json")).expect("navegacao.json válido");
    view! {
        <header class="header">
            <a class="logo" href="/"><span aria-hidden="true">"⊕"</span><span>"AEther Data"</span></a>
            <div class="barra-superior">
                <div class="busca-site" role="search">
                    <label class="sr-only" for="busca-site">"Buscar uma área"</label>
                    <input id="busca-site" type="search" placeholder="Buscar uma área..." autocomplete="off"/>
                    <button type="button" aria-label="Buscar">"⌕"</button>
                    <div class="resultados-busca" role="listbox" aria-label="Resultados da busca"></div>
                </div>
                <nav class="nav" aria-label="Navegação principal">
                    {links.into_iter().map(|item| view! { <a class="nav-item nav-destino" href=item.url>{item.nome}</a> }).collect_view()}
                </nav>
            </div>
        </header>
    }
}

fn pagina_inicial() -> String {
    renderizar(|| view! {
        <div id="pagina" style="--bg-inner:#a91032;--bg-mid:#540c20;--bg-outer:#19050d;--accent:#dc143c;--accent-ink:#ffffff">
            {cabecalho()}
            <div id="particulas" aria-hidden="true"></div>
            <div class="campo campo-bg" aria-hidden="true">{(7..=9).map(|i| view! { <div class=format!("no n{i}")></div> }).collect_view()}</div>
            <main class="hero hero-vazio" id="conteudo"><div class="hero-content">
                <section class="hero-left">
                    <p class="fib-legenda">"PORTFÓLIO INTERATIVO"</p>
                    <h1 class="titulo-display"><span class="fina">"AEther"</span><br/>"Data"</h1>
                    <p class="descricao">"Um espaço para explorar minhas análises e projetos pessoais — e conhecer o raciocínio, as escolhas e os interesses que movem cada ideia."</p>
                </section>
                <div class="hero-centro"><div class="painel-orbita">
                    <section class="painel painel-vazio" aria-label="Composição visual Fibonacci">
                        <div class="fib-espiral" aria-hidden="true"><span>"1"</span><span>"2"</span><span>"3"</span><span>"5"</span><span>"8"</span></div>
                        <p class="painel-grupo">"UMA IDEIA EM MOVIMENTO"</p>
                    </section>
                </div></div>
                <div class="campo campo-fg" aria-hidden="true">{(1..=6).map(|i| view! { <div class=format!("no n{i}")></div> }).collect_view()}</div>
                <aside class="hero-right fib-trilho" aria-label="Ritmo Fibonacci decorativo">
                    <p class="fib-legenda">"RITMO DE EXPLORAÇÃO"</p>
                    <ol>{[1, 2, 3, 5, 8].into_iter().map(|n| view! { <li><span>{format!("{n:02}")}</span></li> }).collect_view()}</ol>
                </aside>
            </div></main>
        </div>
    }).to_string()
}

fn pagina_informacao(path: &str) -> Option<String> {
    let (grupo, titulo, texto) = match path {
        "/analises" => ("ANÁLISES E DASHBOARDS", "Análises e dashboards", "Nesta área, vou reunir análises e dashboards pessoais. A proposta é mostrar não só o resultado, mas a pergunta que orientou a exploração, as escolhas de leitura e o raciocínio que conecta os dados à conclusão."),
        "/automacoes-ia" => ("AUTOMAÇÕES E IA", "Automações e IA", "Aqui vou apresentar experimentos pessoais com automação e inteligência artificial. Quero deixar visíveis as tarefas que despertam minha curiosidade, as decisões por trás de cada abordagem e o que aprendo ao explorar essas ferramentas."),
        "/sobre" => ("SOBRE", "Quem sou eu e o que é a AEther", "Sou Gabriel Barreto. A AEther Data é meu espaço para compartilhar análises, projetos pessoais e os temas que me instigam. Mais que mostrar uma entrega pronta, quero tornar visível como chego a uma ideia, quais decisões tomo e o que aprendo no processo."),
        _ => return None,
    };
    Some(renderizar(move || view! {
        <div id="pagina" style="--bg-inner:#a91032;--bg-mid:#540c20;--bg-outer:#19050d;--accent:#dc143c;--accent-ink:#ffffff">
            {cabecalho()}
            <main class="ferramenta pagina-reservada" id="conteudo">
                <a class="ferramenta-grupo" href="/">"← Início"</a>
                <header><p class="ferramenta-grupo">{grupo}</p><h1 class="ferramenta-titulo">{titulo}</h1><p class="ferramenta-linha">{texto}</p></header>
                <div class="fib-espiral fib-espiral-menor" aria-hidden="true"><span>"1"</span><span>"2"</span><span>"3"</span><span>"5"</span><span>"8"</span></div>
            </main>
        </div>
    }).to_string())
}

async fn pagina(uri: Uri) -> (StatusCode, Html<String>) {
    let path = uri.path();
    let body = if path == "/" { Some(pagina_inicial()) } else { pagina_informacao(path) };
    let Some(body) = body else {
        return (StatusCode::NOT_FOUND, Html("Página não disponível nesta versão experimental.".into()));
    };
    let (titulo, descricao) = match path {
        "/analises" => ("Análises e dashboards | AEther Data", "Análises e dashboards pessoais de Gabriel Barreto: perguntas, decisões de leitura e raciocínio que conectam dados a conclusões."),
        "/automacoes-ia" => ("Automações e IA | AEther Data", "Experimentos pessoais de Gabriel Barreto com automação e inteligência artificial, suas escolhas de abordagem e aprendizados."),
        "/sobre" => ("Sobre Gabriel Barreto e a AEther Data", "Conheça Gabriel Barreto, a proposta da AEther Data e os interesses por trás deste portfólio interativo de análises e projetos pessoais."),
        _ => ("AEther Data | Portfólio interativo de análises e projetos pessoais", "Explore o portfólio interativo de Gabriel Barreto: análises e projetos pessoais que revelam raciocínio, interesses e processo de criação."),
    };
    let html = format!("<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{titulo}</title><meta name=\"description\" content=\"{descricao}\"><meta property=\"og:locale\" content=\"pt_BR\"><meta property=\"og:type\" content=\"website\"><meta property=\"og:site_name\" content=\"AEther Data\"><meta property=\"og:title\" content=\"{titulo}\"><meta property=\"og:description\" content=\"{descricao}\"><link rel=\"stylesheet\" href=\"/css/site.css?v=13\"></head><body><a href=\"#conteudo\" class=\"skip-link\">Pular para o conteúdo</a>{body}<script src=\"/js/efeitos.js?v=4\" defer></script><script src=\"/js/busca.js?v=2\" defer></script><script type=\"module\" src=\"/js/particulas.js?v=4\"></script></body></html>");
    (StatusCode::OK, Html(html))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(pagina)).route("/{*path}", get(pagina))
        .nest_service("/css", ServeDir::new("public/css"))
        .nest_service("/js", ServeDir::new("public/js"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.expect("porta 3001 disponível");
    println!("AEther Data Rust em http://127.0.0.1:3001");
    axum::serve(listener, app).await.expect("servidor HTTP");
}

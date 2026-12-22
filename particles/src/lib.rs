use std::cell::RefCell;

// Formato de saída consumido pelo renderizador WebGL.
#[repr(C)]
#[derive(Clone, Copy)]
struct Projecao {
    x: f32,
    y: f32,
    raio: f32,
    angulo: f32,
    cor: f32,
}

struct Particula {
    pos: [f32; 3],
    velocidade: [f32; 3],
    tamanho: f32,
    angulo: f32,
    cor: f32,
}

struct Cena {
    pontos: Vec<Particula>,
    projecoes: Vec<Projecao>,
    largura: f32,
    altura: f32,
    camera_x: f32,
    camera_y: f32,
}

thread_local! {
    static CENA: RefCell<Cena> = const { RefCell::new(Cena {
        pontos: Vec::new(), projecoes: Vec::new(), largura: 1.0, altura: 1.0,
        camera_x: 0.0, camera_y: 0.0,
    }) };
}

fn projetar(pos: [f32; 3], cena: &Cena) -> (f32, f32, f32) {
    let (sy, cy) = cena.camera_x.sin_cos();
    let (sx, cx) = cena.camera_y.sin_cos();
    let x = pos[0] * cy + pos[2] * sy;
    let z = -pos[0] * sy + pos[2] * cy;
    let y = pos[1] * cx - z * sx;
    let z = pos[1] * sx + z * cx;
    let focal = cena.largura.max(cena.altura) * 0.95;
    let escala = focal / (focal + z).max(focal * 0.22);
    (cena.largura * 0.5 + x * escala, cena.altura * 0.5 + y * escala, escala)
}

fn projetar_cena(cena: &mut Cena) {
    for (i, p) in cena.pontos.iter().enumerate() {
        let (x, y, escala) = projetar(p.pos, cena);
        cena.projecoes[i] = Projecao {
            x, y, raio: (p.tamanho * escala).clamp(0.4, 7.0),
            angulo: p.angulo, cor: p.cor,
        };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn iniciar(quantidade: u32, largura: f32, altura: f32, seed: u32) {
    let mut estado = seed.max(1);
    let mut aleatorio = || {
        estado ^= estado << 13;
        estado ^= estado >> 17;
        estado ^= estado << 5;
        (estado as f64 / u32::MAX as f64) as f32
    };
    CENA.with_borrow_mut(|cena| {
        cena.largura = largura.max(1.0);
        cena.altura = altura.max(1.0);
        cena.camera_x = 0.0;
        cena.camera_y = 0.0;
        cena.pontos.clear();
        cena.projecoes.clear();
        let escala = cena.largura.max(cena.altura);
        for _ in 0..quantidade.min(1200) {
            let z = (aleatorio() - 0.5) * escala * 0.95;
            let perspectiva = 1.0 + z / (escala * 0.95);
            cena.pontos.push(Particula {
                pos: [
                    (aleatorio() - 0.5) * cena.largura * 1.35 * perspectiva,
                    (aleatorio() - 0.5) * cena.altura * 1.35 * perspectiva, z,
                ],
                velocidade: [(aleatorio() - 0.5) * 12.0, (aleatorio() - 0.5) * 12.0, (aleatorio() - 0.5) * 7.0],
                tamanho: 0.75 + aleatorio() * 1.5,
                angulo: aleatorio() * std::f32::consts::TAU,
                cor: (aleatorio() * 3.0).floor().min(2.0),
            });
            cena.projecoes.push(Projecao { x: 0.0, y: 0.0, raio: 0.0, angulo: 0.0, cor: 0.0 });
        }
        projetar_cena(cena);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn atualizar(dt: f32, mouse_x: f32, mouse_y: f32, ativo: u32) {
    let dt = dt.clamp(0.0, 0.05);
    CENA.with_borrow_mut(|cena| {
        let nx = if ativo != 0 { (mouse_x / cena.largura - 0.5).clamp(-0.5, 0.5) } else { 0.0 };
        let ny = if ativo != 0 { (mouse_y / cena.altura - 0.5).clamp(-0.5, 0.5) } else { 0.0 };
        let suavidade = 1.0 - (-5.0 * dt).exp();
        cena.camera_x += (nx * 0.65 - cena.camera_x) * suavidade;
        cena.camera_y += (-ny * 0.48 - cena.camera_y) * suavidade;
        projetar_cena(cena);
        let escala = cena.largura.max(cena.altura);
        let amortecimento = (-1.6 * dt).exp();
        for (p, tela) in cena.pontos.iter_mut().zip(cena.projecoes.iter()) {
            let dx = tela.x - mouse_x;
            let dy = tela.y - mouse_y;
            let distancia = (dx * dx + dy * dy).sqrt();
            if ativo != 0 && distancia > 0.01 && distancia < 230.0 {
                let forca = (1.0 - distancia / 230.0) * 650.0 * dt / (distancia * tela.raio.max(0.75));
                p.velocidade[0] += dx * forca;
                p.velocidade[1] += dy * forca;
                p.velocidade[2] -= (1.0 - distancia / 230.0) * 150.0 * dt;
            }
            let deriva = [p.angulo.cos() * 16.0, p.angulo.sin() * 16.0, 5.0];
            for eixo in 0..3 {
                p.velocidade[eixo] *= amortecimento;
                p.pos[eixo] += (p.velocidade[eixo] + deriva[eixo]) * dt;
            }
            let limites = [cena.largura * 0.9, cena.altura * 0.9, escala * 0.5];
            for (eixo, limite) in limites.into_iter().enumerate() {
                if p.pos[eixo] > limite { p.pos[eixo] = -limite; }
                if p.pos[eixo] < -limite { p.pos[eixo] = limite; }
            }
            p.angulo += dt * 0.35;
        }
        projetar_cena(cena);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn dados() -> *const f32 {
    CENA.with_borrow(|cena| cena.projecoes.as_ptr().cast())
}

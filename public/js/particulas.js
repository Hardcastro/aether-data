// A cena e a perspectiva são calculadas em Rust/Wasm.
function renderizador(canvas) {
  const gl = canvas.getContext('webgl', { alpha: true, premultipliedAlpha: false, antialias: false });
  if (!gl) return null;
  function shader(tipo, fonte) {
    const s = gl.createShader(tipo);
    gl.shaderSource(s, fonte);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s));
    return s;
  }
  const programa = gl.createProgram();
  gl.attachShader(programa, shader(gl.VERTEX_SHADER, `
    attribute vec2 pos;
    attribute float raio;
    attribute float angulo;
    attribute float cor;
    uniform vec2 resolucao;
    uniform float escala;
    varying float a;
    varying float c;
    void main() {
      gl_Position = vec4(pos.x / resolucao.x * 2.0 - 1.0,
                         1.0 - pos.y / resolucao.y * 2.0, 0.0, 1.0);
      gl_PointSize = max(2.0, raio * 3.2 * escala);
      a = angulo;
      c = cor;
    }
  `));
  gl.attachShader(programa, shader(gl.FRAGMENT_SHADER, `
    precision mediump float;
    varying float a;
    varying float c;
    void main() {
      vec2 p = gl_PointCoord * 2.0 - 1.0;
      float s = sin(a), k = cos(a);
      p = mat2(k, -s, s, k) * p;
      p.y *= 1.45;
      float d = abs(p.x) + abs(p.y);
      if (d > 1.0) discard;
      vec3 cor = c < 0.5 ? vec3(0.863, 0.078, 0.235)
               : c < 1.5 ? vec3(0.224, 1.0, 0.078)
                         : vec3(0.784, 0.635, 1.0);
      float facet = step(0.0, p.x) * 0.18 + step(0.0, p.y) * 0.12;
      float shine = 1.0 - smoothstep(0.0, 0.8, abs(p.x - p.y));
      vec3 cristal = cor * (0.62 + facet + shine * 0.48);
      float borda = smoothstep(1.0, 0.78, d);
      gl_FragColor = vec4(cristal, borda * 0.94);
    }
  `));
  gl.linkProgram(programa);
  if (!gl.getProgramParameter(programa, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(programa));
  gl.useProgram(programa);
  const buffer = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
  for (const [nome, tamanho, deslocamento] of [['pos', 2, 0], ['raio', 1, 8], ['angulo', 1, 12], ['cor', 1, 16]]) {
    const atributo = gl.getAttribLocation(programa, nome);
    gl.enableVertexAttribArray(atributo);
    gl.vertexAttribPointer(atributo, tamanho, gl.FLOAT, false, 20, deslocamento);
  }
  const resolucao = gl.getUniformLocation(programa, 'resolucao');
  const escala = gl.getUniformLocation(programa, 'escala');
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
  return (pontos, largura, altura, dpr) => {
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(resolucao, largura, altura);
    gl.uniform1f(escala, dpr);
    gl.bufferData(gl.ARRAY_BUFFER, pontos, gl.DYNAMIC_DRAW);
    gl.drawArrays(gl.POINTS, 0, pontos.length / 5);
  };
}

async function iniciarCampo() {
  const pagina = document.querySelector('#pagina');
  if (!pagina || !window.WebAssembly) return;
  const resposta = await fetch('/js/particulas.wasm?v=3');
  if (!resposta.ok) return;
  const { instance } = await WebAssembly.instantiate(await resposta.arrayBuffer());
  const motor = instance.exports;
  let canvas = document.createElement('canvas');
  canvas.id = 'campo-particulas';
  canvas.setAttribute('aria-hidden', 'true');
  let desenhar;
  try { desenhar = renderizador(canvas); } catch (_) { desenhar = null; }
  if (!desenhar) {
    // Um canvas que já obteve WebGL não pode obter um contexto 2D.
    canvas = canvas.cloneNode();
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const cores = ['#dc143c', '#39ff14', '#c8a2ff'];
    desenhar = (pontos, largura, altura, dpr) => {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, largura, altura);
      for (let i = 0; i < pontos.length; i += 5) {
        const [x, y, raio, angulo, cor] = pontos.subarray(i, i + 5);
        ctx.fillStyle = cores[cor];
        ctx.save();
        ctx.translate(x, y);
        ctx.rotate(angulo);
        ctx.beginPath();
        ctx.moveTo(0, -raio * 1.35);
        ctx.lineTo(raio * 1.1, 0);
        ctx.lineTo(0, raio * 1.35);
        ctx.lineTo(-raio * 1.1, 0);
        ctx.closePath();
        ctx.fill();
        ctx.strokeStyle = 'rgba(255,255,255,.45)';
        ctx.lineWidth = Math.max(.5, raio * .12);
        ctx.beginPath();
        ctx.moveTo(0, -raio * 1.35);
        ctx.lineTo(0, raio * 1.35);
        ctx.moveTo(-raio * 1.1, 0);
        ctx.lineTo(raio * 1.1, 0);
        ctx.stroke();
        ctx.restore();
      }
    };
  }
  pagina.prepend(canvas);
  const movimento = matchMedia('(prefers-reduced-motion: reduce)');
  let escolha = null;
  try { escolha = sessionStorage.getItem('movimento-3d-auto'); } catch (_) {}
  let ligado = escolha !== 'desligado';
  const controle = document.createElement('button');
  controle.id = 'controle-movimento';
  controle.type = 'button';
  pagina.appendChild(controle);
  let largura = 1, altura = 1, quantidade = 0, dpr = 1, ultimo = 0, quadro = 0;
  let mouseX = 0, mouseY = 0, ativo = 0;
  function pintar() {
    const pontos = new Float32Array(motor.memory.buffer, motor.dados(), quantidade * 5);
    desenhar(pontos, largura, altura, dpr);
  }
  function redimensionar() {
    largura = Math.max(1, innerWidth);
    altura = Math.max(1, innerHeight);
    dpr = Math.min(devicePixelRatio || 1, 2);
    canvas.width = Math.round(largura * dpr);
    canvas.height = Math.round(altura * dpr);
    quantidade = Math.min(550, Math.max(55, Math.round(largura * altura / 5500)));
    motor.iniciar(quantidade, largura, altura, 7319);
    pintar();
  }
  function animar(tempo) {
    quadro = 0;
    if (!ligado) { ultimo = 0; return; }
    const dt = ultimo ? (tempo - ultimo) / 1000 : 0;
    ultimo = tempo;
    motor.atualizar(dt * (movimento.matches ? 0.45 : 1), mouseX, mouseY, ativo);
    pintar();
    quadro = requestAnimationFrame(animar);
  }
  function retomar() {
    if (quadro) cancelAnimationFrame(quadro);
    quadro = 0;
    ultimo = 0;
    controle.textContent = ligado ? 'Movimento 3D ligado' : 'Ativar movimento 3D';
    controle.setAttribute('aria-pressed', String(ligado));
    if (ligado) quadro = requestAnimationFrame(animar);
    else pintar();
  }
  addEventListener('pointermove', e => {
    if (e.pointerType === 'touch') return;
    mouseX = e.clientX; mouseY = e.clientY; ativo = 1;
  }, { passive: true });
  document.documentElement.addEventListener('pointerleave', () => { ativo = 0; });
  addEventListener('blur', () => { ativo = 0; });
  addEventListener('resize', redimensionar, { passive: true });
  controle.addEventListener('click', () => {
    ligado = !ligado;
    escolha = ligado ? 'ligado' : 'desligado';
    try { sessionStorage.setItem('movimento-3d-auto', escolha); } catch (_) {}
    retomar();
  });
  document.addEventListener('visibilitychange', retomar);
  movimento.addEventListener('change', () => {
    retomar();
  });
  redimensionar();
  retomar();
}
iniciarCampo().catch(() => { /* A página continua disponível sem WebGL ou Wasm. */ });

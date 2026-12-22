// Efeitos opcionais. A navegação e o conteúdo funcionam sem JavaScript.
(() => {
  const reduzido = matchMedia('(prefers-reduced-motion: reduce)');
  const painel = document.querySelector('.painel');
  const frente = document.querySelector('.campo-fg');
  const fundo = document.querySelector('.campo-bg');
  addEventListener('keydown', e => {
    if (e.altKey || e.ctrlKey || e.metaKey || e.target.closest?.('input, textarea, select, [contenteditable]')) return;
    const link = e.key === 'ArrowLeft' ? document.querySelector('[aria-label="Anterior"]') : e.key === 'ArrowRight' ? document.querySelector('[aria-label="Próximo"]') : null;
    if (link) { e.preventDefault(); link.click(); }
  });
  if (!painel || reduzido.matches) return;
  let x = 0, y = 0, suaveX = 0, suaveY = 0;
  addEventListener('pointermove', e => {
    x = e.clientX / innerWidth - 0.5;
    y = e.clientY / innerHeight - 0.5;
  }, { passive: true });
  document.addEventListener('pointerleave', () => { x = 0; y = 0; });
  function quadro() {
    if (reduzido.matches) { painel.style.transform = ''; return; }
    suaveX += (x - suaveX) * 0.05;
    suaveY += (y - suaveY) * 0.05;
    painel.style.transform = `rotateY(${suaveX * 12}deg) rotateX(${-suaveY * 8}deg)`;
    if (frente) frente.style.transform = `translate(${suaveX * 60}px,${suaveY * 60}px)`;
    if (fundo) fundo.style.transform = `translate(${-suaveX * 30}px,${-suaveY * 30}px)`;
    requestAnimationFrame(quadro);
  }
  requestAnimationFrame(quadro);
})();

// Reflexos e inclinação sutil ligam visualmente o cursor aos controles da cena.
(() => {
  const movimentoReduzido = matchMedia('(prefers-reduced-motion: reduce)');
  if (movimentoReduzido.matches) return;
  const elementos = document.querySelectorAll(
    '.cartao, .nav-destino, .busca-site, .painel, .btn-primario, .btn-secundario, .nav-arrow, #controle-movimento'
  );
  for (const elemento of elementos) {
    elemento.classList.add('aether-interativo');
    elemento.addEventListener('pointermove', evento => {
      if (evento.pointerType === 'touch') return;
      const caixa = elemento.getBoundingClientRect();
      const x = Math.max(0, Math.min(1, (evento.clientX - caixa.left) / caixa.width));
      const y = Math.max(0, Math.min(1, (evento.clientY - caixa.top) / caixa.height));
      elemento.style.setProperty('--spot-x', `${x * 100}%`);
      elemento.style.setProperty('--spot-y', `${y * 100}%`);
      if (elemento.matches('.cartao, .nav-destino, .btn-primario, .btn-secundario, .nav-arrow, #controle-movimento')) {
        elemento.style.setProperty('--tilt-x', `${(x - .5) * 7}deg`);
        elemento.style.setProperty('--tilt-y', `${(.5 - y) * 7}deg`);
      }
    }, { passive: true });
    elemento.addEventListener('pointerleave', () => {
      elemento.style.setProperty('--spot-x', '50%');
      elemento.style.setProperty('--spot-y', '50%');
      elemento.style.setProperty('--tilt-x', '0deg');
      elemento.style.setProperty('--tilt-y', '0deg');
    });
  }
})();

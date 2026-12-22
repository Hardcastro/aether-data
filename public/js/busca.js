(() => {
  const campo = document.querySelector('#busca-site');
  const botao = document.querySelector('.busca-site button');
  const saida = document.querySelector('.resultados-busca');
  const nav = document.querySelector('.nav');
  if (!campo || !botao || !nav || !saida) return;
  const areas = [...nav.querySelectorAll('a')].map(link => ({
    nome: link.textContent.trim(),
    href: link.getAttribute('href'),
    texto: link.textContent.toLocaleLowerCase('pt-BR'),
  }));
  function atualizar() {
    const termo = campo.value.trim().toLocaleLowerCase('pt-BR');
    saida.replaceChildren();
    saida.hidden = !termo;
    if (!termo) return;
    const encontrados = areas.filter(area => area.texto.includes(termo));
    if (!encontrados.length) {
      const vazio = document.createElement('p');
      vazio.textContent = 'Nenhuma área encontrada';
      saida.append(vazio);
      return;
    }
    for (const area of encontrados) {
      const a = document.createElement('a');
      a.href = area.href;
      a.setAttribute('role', 'option');
      a.textContent = area.nome;
      saida.append(a);
    }
  }
  campo.addEventListener('input', atualizar);
  campo.addEventListener('focus', atualizar);
  botao.addEventListener('click', () => {
    atualizar();
    if (!campo.value.trim()) { campo.focus(); return; }
    saida.querySelector('a')?.click();
  });
  document.addEventListener('pointerdown', e => {
    if (!e.target.closest('.busca-site')) { saida.hidden = true; }
  });
  campo.addEventListener('keydown', e => {
    if (e.key === 'Escape') { campo.value = ''; atualizar(); saida.hidden = true; }
    if (e.key === 'Enter' && !saida.hidden) {
      e.preventDefault();
      saida.querySelector('a')?.click();
    }
  });
})();

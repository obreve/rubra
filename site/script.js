(() => {
  const root = document.documentElement;
  const themeToggle = document.getElementById("themeToggle");
  const themeIcon = document.getElementById("themeIcon");
  const copyCode = document.getElementById("copyCode");
  const exampleCode = document.getElementById("exampleCode");

  const REPOSITORIO = "obreve/rubra";
  const DOWNLOAD = `https://github.com/${REPOSITORIO}/releases/latest/download/`;

  function getPreferredTheme() {
    const saved = localStorage.getItem("rubra-theme");

    if (saved === "light" || saved === "dark") {
      return saved;
    }

    const prefersDark =
      window.matchMedia &&
      window.matchMedia("(prefers-color-scheme: dark)").matches;

    return prefersDark ? "dark" : "light";
  }

  function applyTheme(theme) {
    root.setAttribute("data-theme", theme);
    localStorage.setItem("rubra-theme", theme);
    themeIcon.textContent = theme === "dark" ? "☀" : "☾";
  }

  function toggleTheme() {
    const current = root.getAttribute("data-theme");
    applyTheme(current === "dark" ? "light" : "dark");
  }

  async function copiar(texto, botao) {
    const original = botao.textContent;

    try {
      await navigator.clipboard.writeText(texto);
    } catch {
      const area = document.createElement("textarea");

      area.value = texto;
      document.body.appendChild(area);
      area.select();
      document.execCommand("copy");
      area.remove();
    }

    botao.textContent = "Copiado";

    setTimeout(() => {
      botao.textContent = original;
    }, 1200);
  }

  // Sistema do visitante, para sugerir o download certo.
  function detectarSistema() {
    const dados = navigator.userAgentData;
    const plataforma = ((dados && dados.platform) || navigator.platform || "").toLowerCase();
    const agente = navigator.userAgent.toLowerCase();

    if (plataforma.includes("win") || agente.includes("windows")) return "windows";
    if (plataforma.includes("mac") || agente.includes("mac os")) return "macos";
    if (plataforma.includes("linux") || agente.includes("linux")) return "linux";
    return null;
  }

  function sugerirDownload() {
    const sistema = detectarSistema();
    const botao = document.getElementById("botaoDownload");

    if (!sistema || !botao) return;

    const cartao = document.querySelector(`.platform[data-sistema="${sistema}"]`);
    if (cartao) cartao.classList.add("destaque");

    if (sistema === "windows") {
      botao.href = `${DOWNLOAD}rubra-windows-x64-setup.exe`;
      botao.textContent = "Baixar para Windows";
    } else if (sistema === "macos") {
      botao.textContent = "Instalar no macOS";
    } else {
      botao.textContent = "Instalar no Linux";
    }
  }

  // Versão mais recente, direto do GitHub. Se não for possível consultar,
  // a página continua com o texto padrão e os links (que sempre apontam para a última versão).
  async function mostrarUltimaVersao() {
    try {
      const resposta = await fetch(`https://api.github.com/repos/${REPOSITORIO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" }
      });

      if (!resposta.ok) return;

      const versao = await resposta.json();
      const numero = String(versao.tag_name || "").replace(/^v/, "");

      if (!numero) return;

      document.querySelectorAll("[data-versao]").forEach(elemento => {
        elemento.textContent = `Rubra ${numero}`;
      });

      if (versao.published_at) {
        const data = new Date(versao.published_at).toLocaleDateString("pt-BR");

        document.querySelectorAll("[data-data]").forEach(elemento => {
          elemento.textContent = ` · publicada em ${data}`;
        });
      }
    } catch {
      // Sem conexão com o GitHub: mantém o conteúdo padrão.
    }
  }

  applyTheme(getPreferredTheme());

  themeToggle.addEventListener("click", toggleTheme);
  copyCode.addEventListener("click", () => copiar(exampleCode.innerText, copyCode));

  document.querySelectorAll(".copy-command").forEach(botao => {
    botao.addEventListener("click", () => {
      copiar(botao.parentElement.querySelector("code").innerText, botao);
    });
  });

  sugerirDownload();
  mostrarUltimaVersao();
})();

// Tema, aparición suave al desplazarse y sección activa en el menú.
(function () {
  var raiz = document.documentElement;
  var consulta = matchMedia("(prefers-color-scheme: dark)");

  function aplicar(t) {
    localStorage.setItem("theme", t);
    raiz.dataset.tema = t;
    raiz.classList.toggle("dark", t === "dark" || (t === "system" && consulta.matches));
  }
  var boton = document.getElementById("apar-btn");
  var panel = document.getElementById("apar-panel");
  var modos = Array.prototype.slice.call(document.querySelectorAll("[data-tema]")).filter(function (b) { return b.tagName === "BUTTON"; });
  var paletas = Array.prototype.slice.call(document.querySelectorAll("[data-paleta]")).filter(function (b) { return b.tagName === "BUTTON"; });
  function marcar() {
    modos.forEach(function (b) { b.setAttribute("aria-pressed", String(b.dataset.tema === raiz.dataset.tema)); });
    paletas.forEach(function (b) { b.setAttribute("aria-pressed", String(b.dataset.paleta === raiz.dataset.paleta)); });
  }
  function abrir(si) {
    panel.hidden = !si;
    boton.setAttribute("aria-expanded", String(si));
  }
  boton.addEventListener("click", function () { abrir(panel.hidden); });
  modos.forEach(function (b) { b.addEventListener("click", function () { aplicar(b.dataset.tema); marcar(); }); });
  paletas.forEach(function (b) {
    b.addEventListener("click", function () {
      raiz.dataset.paleta = b.dataset.paleta;
      localStorage.setItem("palette", b.dataset.paleta);
      marcar();

    });
  });
  document.addEventListener("click", function (ev) {
    if (!panel.hidden && !panel.contains(ev.target) && !boton.contains(ev.target)) abrir(false);
  });
  document.addEventListener("keydown", function (ev) {
    if (ev.key === "Escape" && !panel.hidden) { abrir(false); boton.focus(); }
  });
  marcar();

  // Bloques desplegables: se abren y cierran con una animación de altura (CSS)
  Array.prototype.slice.call(document.querySelectorAll(".desp-cab")).forEach(function (b) {
    b.addEventListener("click", function () {
      var d = b.closest(".desp");
      var abrir = !d.classList.contains("abierto");
      d.classList.toggle("abierto", abrir);
      b.setAttribute("aria-expanded", String(abrir));
    });
  });

  consulta.addEventListener("change", function () {
    if (raiz.dataset.tema === "system") aplicar("system");
  });

  var items = Array.prototype.slice.call(document.querySelectorAll("[data-anim], [data-linea]"));
  function mostrar(el) { el.classList.add("is-visible"); }
  if (!("IntersectionObserver" in window)) {
    items.forEach(mostrar);
  } else {
    var obs = new IntersectionObserver(function (entradas) {
      entradas.forEach(function (en) {
        if (en.isIntersecting) { mostrar(en.target); obs.unobserve(en.target); }
      });
    }, { threshold: 0.12, rootMargin: "0px 0px -40px 0px" });
    items.forEach(function (el) { obs.observe(el); });
  }
  // Red de seguridad: si el navegador no avisa de la visibilidad, se muestra todo igualmente
  setTimeout(function () { items.forEach(mostrar); }, 3500);

  var enlaces = Array.prototype.slice.call(document.querySelectorAll(".cab a"));
  var secciones = document.querySelectorAll("section[id]");
  if ("IntersectionObserver" in window) {
    var menu = new IntersectionObserver(function (entradas) {
      entradas.forEach(function (en) {
        if (!en.isIntersecting) return;
        enlaces.forEach(function (a) {
          var ids = (a.dataset.sec || "").split(" ");
          a.classList.toggle("activo", ids.indexOf(en.target.id) !== -1);
        });
      });
    }, { threshold: 0.3 });
    secciones.forEach(function (s) { menu.observe(s); });
  }
})();

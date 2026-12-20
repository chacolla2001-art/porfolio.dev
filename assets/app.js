// Tema, aparición suave al desplazarse y sección activa en el menú.
(function () {
  var raiz = document.documentElement;
  var consulta = matchMedia("(prefers-color-scheme: dark)");

  function aplicar(t) {
    localStorage.setItem("theme", t);
    raiz.dataset.tema = t;
    raiz.classList.toggle("dark", t === "dark" || (t === "system" && consulta.matches));
  }
  // Modo: día → noche → auto → día. Paleta: recorre la lista y vuelve a la primera.
  var MODOS = ["light", "dark", "system"];
  var bModo = document.getElementById("modo-btn");
  var bPal = document.getElementById("paleta-btn");
  var paletas = bPal.dataset.paletas.split(",").map(function (p) { var s = p.split(":"); return { id: s[0], nom: s[1] }; });
  function rotular() {
    var n = bModo.dataset["n" + raiz.dataset.tema.charAt(0).toUpperCase() + raiz.dataset.tema.slice(1)];
    bModo.setAttribute("aria-label", n); bModo.title = n;
    var p = paletas.filter(function (x) { return x.id === raiz.dataset.paleta; })[0] || paletas[0];
    var t = bPal.dataset.pre + ": " + p.nom;
    bPal.setAttribute("aria-label", t); bPal.title = t;
  }
  bModo.addEventListener("click", function () {
    aplicar(MODOS[(MODOS.indexOf(raiz.dataset.tema) + 1) % MODOS.length]);
    rotular();
  });
  bPal.addEventListener("click", function () {
    var i = paletas.map(function (x) { return x.id; }).indexOf(raiz.dataset.paleta);
    var sig = paletas[(i + 1) % paletas.length].id;
    raiz.dataset.paleta = sig;
    localStorage.setItem("palette", sig);
    rotular();
  });
  rotular();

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

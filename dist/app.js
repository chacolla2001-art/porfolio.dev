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

  // Menú: se marca la sección cuyo comienzo ya pasó el 40 % de la pantalla (misma regla que el índice).
  var enlaces = Array.prototype.slice.call(document.querySelectorAll(".cab a[data-sec]"));
  var secciones = Array.prototype.slice.call(document.querySelectorAll("section[id]"));
  var esperaMenu = false;
  function marcarMenu() {
    esperaMenu = false;
    var actual = null;
    secciones.forEach(function (s) { if (s.getBoundingClientRect().top <= innerHeight * 0.4) actual = s.id; });
    if (document.documentElement.scrollHeight - innerHeight - scrollY < 4 && secciones.length) actual = secciones[secciones.length - 1].id;
    enlaces.forEach(function (a) {
      a.classList.toggle("activo", !!actual && (a.dataset.sec || "").split(" ").indexOf(actual) !== -1);
    });
  }
  addEventListener("scroll", function () { if (!esperaMenu) { esperaMenu = true; requestAnimationFrame(marcarMenu); } }, { passive: true });
  marcarMenu();
})();

// Recorrido: barra de progreso arriba y capítulo activo en el índice lateral.
(function () {
  var barra = document.querySelector(".progreso span");
  var enlaces = Array.prototype.slice.call(document.querySelectorAll(".indice a"));
  if (!barra || !enlaces.length) return;
  // «Lo que construí» abarca el proyecto destacado y la lista de proyectos.
  var partes = { featured: ["featured", "projects"] };
  var caps = enlaces.map(function (a) {
    var id = a.dataset.cap;
    return { a: a, secs: (partes[id] || [id]).map(function (s) { return document.getElementById(s); }).filter(Boolean) };
  });
  var pendiente = false;
  function actualizar() {
    pendiente = false;
    var doc = document.documentElement;
    var max = doc.scrollHeight - innerHeight;
    barra.style.setProperty("--p", max > 0 ? Math.min(1, scrollY / max).toFixed(4) : "0");
    var linea = innerHeight * 0.4, activo = -1;
    caps.forEach(function (c, i) {
      if (c.secs.length && c.secs[0].getBoundingClientRect().top <= linea) activo = i;
    });
    if (max - scrollY < 4) activo = caps.length - 1; // al final siempre se marca Contacto
    caps.forEach(function (c, i) {
      c.a.classList.toggle("activo", i === activo);
      c.a.classList.toggle("visto", i < activo);
      if (i === activo) c.a.setAttribute("aria-current", "step"); else c.a.removeAttribute("aria-current");
    });
  }
  addEventListener("scroll", function () { if (!pendiente) { pendiente = true; requestAnimationFrame(actualizar); } }, { passive: true });
  addEventListener("resize", actualizar);
  actualizar();
})();

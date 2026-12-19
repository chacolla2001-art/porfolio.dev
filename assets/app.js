// Tema, aparición suave al desplazarse y sección activa en el menú.
(function () {
  var raiz = document.documentElement;
  var orden = ["dark", "light", "system"];
  var consulta = matchMedia("(prefers-color-scheme: dark)");

  function aplicar(t) {
    localStorage.setItem("theme", t);
    raiz.dataset.tema = t;
    raiz.classList.toggle("dark", t === "dark" || (t === "system" && consulta.matches));
  }
  document.getElementById("tema").addEventListener("click", function () {
    var actual = raiz.dataset.tema || "dark";
    aplicar(orden[(orden.indexOf(actual) + 1) % orden.length]);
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

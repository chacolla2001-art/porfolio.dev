//! Contenido del portafolio, en español e inglés. Todo sale del CV vigente y de los
//! repositorios reales: nada de aquí se inventa. Para cambiar un texto, se edita aquí
//! (cada texto es un par `T("español", "english")`) y se regenera con `cargo run`.

pub const SITIO: &str = "https://porfolio-dev-amber.vercel.app";
pub const GH: &str = "https://github.com/chacolla2001-art/";
pub const CORREO: &str = "chacolla43@gmail.com";
pub const WHATSAPP: &str = "https://wa.me/59176591390";
pub const LINKEDIN: &str = "https://linkedin.com/in/pedro-chacolla-b18918359";
pub const GITHUB: &str = "https://github.com/chacolla2001-art";

#[derive(Clone, Copy, PartialEq)]
pub enum Idioma {
    Es,
    En,
}

impl Idioma {
    pub const TODOS: [Idioma; 2] = [Idioma::En, Idioma::Es];

    pub fn otro(self) -> Idioma {
        match self {
            Idioma::Es => Idioma::En,
            Idioma::En => Idioma::Es,
        }
    }
    pub fn codigo(self) -> &'static str {
        match self {
            Idioma::Es => "es",
            Idioma::En => "en",
        }
    }
    /// Texto corto para el selector («ES» / «EN»).
    pub fn siglas(self) -> &'static str {
        match self {
            Idioma::Es => "ES",
            Idioma::En => "EN",
        }
    }
    /// Ruta de la página de inicio. El inglés es el idioma por defecto (raíz del sitio).
    pub fn inicio(self) -> &'static str {
        match self {
            Idioma::En => "/",
            Idioma::Es => "/es/",
        }
    }
    pub fn proyecto(self, slug: &str) -> String {
        match self {
            Idioma::En => format!("/projects/{slug}/"),
            Idioma::Es => format!("/es/proyectos/{slug}/"),
        }
    }
}

/// Un texto en dos idiomas: (español, inglés).
#[derive(Clone, Copy)]
pub struct T(pub &'static str, pub &'static str);

impl T {
    pub fn g(self, l: Idioma) -> &'static str {
        match l {
            Idioma::Es => self.0,
            Idioma::En => self.1,
        }
    }
}

pub struct Enlace {
    pub texto: T,
    pub url: &'static str,
}

// ---------- Enfoque: 3 full stacks y 3 gestores de bases de datos ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Estado {
    EnUso,
    EnConstruccion,
}

impl Estado {
    pub fn etiqueta(self, l: Idioma) -> &'static str {
        match (self, l) {
            (Estado::EnUso, Idioma::Es) => "En uso",
            (Estado::EnUso, Idioma::En) => "In use",
            (Estado::EnConstruccion, Idioma::Es) => "En construcción",
            (Estado::EnConstruccion, Idioma::En) => "In progress",
        }
    }
}

pub struct Stack {
    pub numero: &'static str,
    pub nombre: T,
    pub capas: &'static [(T, T)],
    pub estado: Estado,
    pub motivo: T,
    pub proyectos: &'static [Enlace],
    pub siguiente: Option<T>,
}

pub const STACKS: &[Stack] = &[
    Stack {
        numero: "01",
        nombre: T("TypeScript: Next.js y Node.js", "TypeScript: Next.js and Node.js"),
        capas: &[
            (T("Interfaz", "Frontend"), T("React · Next.js · Tailwind CSS", "React · Next.js · Tailwind CSS")),
            (T("Servidor", "Backend"), T("Node.js · TypeScript · Prisma · NextAuth", "Node.js · TypeScript · Prisma · NextAuth")),
            (T("Datos", "Data"), T("PostgreSQL", "PostgreSQL")),
        ],
        estado: Estado::EnUso,
        motivo: T(
            "React, TypeScript y Node.js son lo que más piden las ofertas full stack, sobre todo las remotas.",
            "React, TypeScript and Node.js are what full stack job postings ask for most, especially remote ones.",
        ),
        proyectos: &[
            Enlace { texto: T("Novatech RRHH", "Novatech HR"), url: "novatech-rrhh" },
            Enlace { texto: T("SMB Commerce", "SMB Commerce"), url: "smb-commerce-platform" },
            Enlace { texto: T("Retail Inventory", "Retail Inventory"), url: "retail-inventory-platform" },
            Enlace { texto: T("SaaS Auth Service", "SaaS Auth Service"), url: "saas-auth-service" },
        ],
        siguiente: None,
    },
    Stack {
        numero: "02",
        nombre: T("Java: Spring Boot", "Java: Spring Boot"),
        capas: &[
            (T("Interfaz", "Frontend"), T("HTML, CSS y JavaScript hoy; Angular a continuación", "HTML, CSS and JavaScript today; Angular next")),
            (T("Servidor", "Backend"), T("Java 21 · Spring Boot 3 · Spring Data JPA · Hibernate", "Java 21 · Spring Boot 3 · Spring Data JPA · Hibernate")),
            (T("Datos", "Data"), T("PostgreSQL (H2 en las pruebas)", "PostgreSQL (H2 in tests)")),
        ],
        estado: Estado::EnConstruccion,
        motivo: T(
            "Java es de los lenguajes más presentes en las ofertas de backend, y Spring Boot es su estándar en las empresas.",
            "Java is one of the most common languages in backend job postings, and Spring Boot is its enterprise standard.",
        ),
        proyectos: &[Enlace { texto: T("Inventario con Spring Boot", "Inventory with Spring Boot"), url: "https://github.com/chacolla2001-art/inventario-spring" }],
        siguiente: Some(T(
            "Rehacer la interfaz con Angular sobre la API que ya existe y sumar pruebas contra una base real.",
            "Rebuild the interface with Angular on top of the existing API and add tests against a real database.",
        )),
    },
    Stack {
        numero: "03",
        nombre: T("Python: FastAPI", "Python: FastAPI"),
        capas: &[
            (T("Interfaz", "Frontend"), T("React · TypeScript · Vite", "React · TypeScript · Vite")),
            (T("Servidor", "Backend"), T("Python 3.12 · FastAPI · SQLAlchemy 2 · Pydantic · pytest", "Python 3.12 · FastAPI · SQLAlchemy 2 · Pydantic · pytest")),
            (T("Datos", "Data"), T("PostgreSQL (SQLite en las pruebas)", "PostgreSQL (SQLite in tests)")),
        ],
        estado: Estado::EnConstruccion,
        motivo: T(
            "Python aparece en cerca de la mitad de las ofertas de tecnología, y FastAPI es de los frameworks que más crecen en ellas.",
            "Python appears in nearly half of tech job postings, and FastAPI is one of the fastest-growing frameworks in them.",
        ),
        proyectos: &[
            Enlace { texto: T("Billetera API", "Wallet API"), url: "https://github.com/chacolla2001-art/billetera-api" },
            Enlace { texto: T("KPI Observability", "KPI Observability"), url: "kpi-observability-platform" },
        ],
        siguiente: Some(T(
            "Publicar la Billetera API con su interfaz en React como demo en línea.",
            "Publish the Wallet API with its React interface as an online demo.",
        )),
    },
];

pub struct BaseDatos {
    pub nombre: &'static str,
    pub estado: Estado,
    pub motivo: T,
    pub evidencia: T,
    pub siguiente: Option<T>,
}

pub const BASES: &[BaseDatos] = &[
    BaseDatos {
        nombre: "PostgreSQL",
        estado: Estado::EnUso,
        motivo: T(
            "La base más usada y mejor valorada por los desarrolladores, y de las primeras en ofertas de empleo.",
            "The most used and most admired database among developers, and among the first in job postings.",
        ),
        evidencia: T(
            "Neon en Novatech, SMB, Retail, SaaS Auth y KPI; Supabase en Punto de recojo.",
            "Neon in Novatech, SMB, Retail, SaaS Auth and KPI; Supabase in Punto de recojo.",
        ),
        siguiente: None,
    },
    BaseDatos {
        nombre: "MySQL",
        estado: Estado::EnConstruccion,
        motivo: T(
            "Entre las bases más extendidas del mundo y la que más se aprende al empezar.",
            "Among the most widespread databases in the world and the one most people learn first.",
        ),
        evidencia: T("Aún sin proyecto publicado.", "No published project yet."),
        siguiente: Some(T(
            "Correr el inventario de Spring Boot sobre MySQL, con pruebas.",
            "Run the Spring Boot inventory on MySQL, with tests.",
        )),
    },
    BaseDatos {
        nombre: "SQL Server",
        estado: Estado::EnConstruccion,
        motivo: T(
            "Muy presente en ofertas de empleo de empresas y en el mundo .NET.",
            "Very common in enterprise job postings and in the .NET world.",
        ),
        evidencia: T("Aún sin proyecto publicado.", "No published project yet."),
        siguiente: Some(T(
            "Correr la Billetera API sobre SQL Server, con pruebas.",
            "Run the Wallet API on SQL Server, with tests.",
        )),
    },
];

pub const OTRAS_BASES: T = T(
    "También he trabajado con MongoDB (Marketing Content, Realtime Ops y Collaborative Workboard).",
    "I have also worked with MongoDB (Marketing Content, Realtime Ops and Collaborative Workboard).",
);

// ---------- Proyectos (cada uno tiene su propia página) ----------

pub struct Proyecto {
    pub slug: &'static str,
    pub titulo: T,
    pub repo: Option<&'static str>,
    pub demo: &'static str,
    pub imagen: Option<&'static str>,
    pub imagen_movil: Option<&'static str>,
    pub color: &'static str,
    pub periodo: T,
    pub contexto: T,
    pub descripcion: T,
    pub etiquetas: &'static [&'static str],
    pub destacado: bool,
    /// Número (1 a 3) del stack de «Enfoque» al que pertenece, si aplica.
    pub stack: Option<usize>,
    /// Bloques del caso de estudio (solo el proyecto principal los tiene).
    pub bloques: &'static [(T, T)],
    pub nota: Option<T>,
}

pub const PRINCIPAL: usize = 0;

// Fechas: primer y último commit del repositorio. Las empresas de los datos de ejemplo
// (SurtiBolivia, NovaTech, OpsBoard) son ficticias.
pub const PROYECTOS: &[Proyecto] = &[
    Proyecto {
        slug: "punto-de-recojo",
        titulo: T("Punto de recojo: control de paquetes", "Punto de recojo: package control"),
        repo: None,
        demo: "https://punto-de-recojo.vercel.app",
        imagen: Some("/projects/punto-de-recojo.png"),
        imagen_movil: Some("/projects/punto-de-recojo-cliente.png"),
        color: "#6F4528",
        periodo: T("Diciembre 2026", "December 2026"),
        contexto: T(
            "Una app para que un punto de recojo en La Paz y El Alto sepa dónde está cada paquete, quién lo recoge y cuánto se cobró.",
            "An app that lets a pickup point in La Paz and El Alto know where each package is, who collects it and how much was charged.",
        ),
        descripcion: T(
            "Registro de paquetes con fotos y código, avisos por WhatsApp, traslados entre sucursales, entrega, cobro y caja del día.",
            "Package registration with photos and a code, WhatsApp notices, transfers between branches, handover, payment and daily cash.",
        ),
        etiquetas: &["JavaScript", "Supabase", "PostgreSQL", "Vercel", "Mobile PWA"],
        destacado: false,
        stack: None,
        bloques: &[
            (
                T("El problema", "The problem"),
                T(
                    "Un punto de recojo recibe paquetes de vendedores en línea para entregarlos a sus compradores. Llevar eso en cuadernos y chats hace que se pierdan códigos, cobros y fotos.",
                    "A pickup point receives packages from online sellers to hand them to their buyers. Keeping track of that in notebooks and chats makes codes, payments and photos get lost.",
                ),
            ),
            (
                T("Lo que hace", "What it does"),
                T(
                    "La paquetería registra cada paquete con fotos y un código de 5 caracteres, avisa por WhatsApp, lo traslada entre sucursales, lo entrega y cobra. Lleva la caja del día y el saldo de cada vendedor. El cliente ve desde su celular sus paquetes y el código para recogerlos.",
                    "The pickup staff register each package with photos and a 5-character code, notify the buyer on WhatsApp, move it between branches, hand it over and collect payment. The app keeps the daily cash and each seller's balance. Customers see their packages and pickup code from their phone.",
                ),
            ),
            (
                T("Cómo está hecho", "How it is built"),
                T(
                    "JavaScript sin dependencias ni paso de compilación, con Supabase (base de datos, cuentas y fotos) y publicación automática en Vercel. Un cliente solo ve un paquete si el código y su celular coinciden. Tema claro y oscuro con contraste verificado.",
                    "Dependency-free JavaScript with no build step, using Supabase (database, accounts and photos) and automatic deployment on Vercel. A customer only sees a package if the code and their phone number match. Light and dark themes with verified contrast.",
                ),
            ),
        ],
        nota: Some(T(
            "La app publicada pide iniciar sesión: el panel de la paquetería es para el personal del punto. Las capturas son del modo de demostración, con paquetes y personas de ejemplo.",
            "The published app requires signing in: the staff panel is for the pickup point's team. The screenshots come from the demo mode, with sample packages and people.",
        )),
    },
    Proyecto {
        slug: "novatech-rrhh",
        titulo: T("Novatech RRHH", "Novatech HR"),
        repo: Some("novatech-rrhh"),
        demo: "https://novatech-rrhh.vercel.app",
        imagen: Some("/projects/novatech-rrhh.png"),
        imagen_movil: None,
        color: "#1F5F8B",
        periodo: T("15 – 20 abr. 2026", "Apr 15–20, 2026"),
        contexto: T(
            "Recursos humanos de una empresa de servicios ficticia en La Paz: 20 empleados en 9 departamentos, planilla en bolivianos.",
            "Human resources for a fictional services company in La Paz: 20 employees in 9 departments, payroll in bolivianos.",
        ),
        descripcion: T(
            "Sistema de recursos humanos para gestionar empleados, asistencia, permisos, planilla, contratos y reportes.",
            "Human resources system to manage employees, attendance, leave, payroll, contracts and reports.",
        ),
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "NextAuth"],
        destacado: true,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "novatech-contabilidad",
        titulo: T("Novatech Contabilidad", "Novatech Accounting"),
        repo: Some("novatech-contabilidad"),
        demo: "https://novatech-contabilidad.vercel.app",
        imagen: Some("/projects/novatech-contabilidad.png"),
        imagen_movil: None,
        color: "#24426B",
        periodo: T("15 – 20 abr. 2026", "Apr 15–20, 2026"),
        contexto: T(
            "Contabilidad de la misma empresa ficticia: plan de cuentas, libros y facturación con montos en bolivianos.",
            "Accounting for the same fictional company: chart of accounts, ledgers and invoicing with amounts in bolivianos.",
        ),
        descripcion: T(
            "Módulo contable para registrar ingresos y egresos, asientos, libro diario y mayor, facturas y reportes.",
            "Accounting module to record income and expenses, journal entries, general journal and ledger, invoices and reports.",
        ),
        etiquetas: &["Nuxt 4", "Vue 3", "Prisma", "PostgreSQL (Neon)", "Chart.js"],
        destacado: false,
        stack: None,
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "habit-tracker-reactnative",
        titulo: T("Habit Tracker React Native", "Habit Tracker React Native"),
        repo: Some("habit-tracker-reactnative"),
        demo: "https://habit-tracker-reactnative.vercel.app",
        imagen: Some("/projects/habit-tracker-reactnative.png"),
        imagen_movil: None,
        color: "#B8731F",
        periodo: T("14 – 20 abr. 2026", "Apr 14–20, 2026"),
        contexto: T(
            "App personal que guarda los datos en el propio dispositivo; la versión web se genera con Expo.",
            "Personal app that stores data on the device itself; the web version is generated with Expo.",
        ),
        descripcion: T(
            "App móvil para registrar y seguir hábitos diarios, con racha, calendario, logros y estadísticas.",
            "Mobile app to log and track daily habits, with streaks, calendar, achievements and statistics.",
        ),
        etiquetas: &["React Native", "Expo", "TypeScript"],
        destacado: false,
        stack: None,
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "habit-tracker-flutter",
        titulo: T("Habit Tracker Flutter", "Habit Tracker Flutter"),
        repo: Some("habit-tracker-flutter"),
        demo: "https://habit-tracker-flutter-rho.vercel.app",
        imagen: None,
        imagen_movil: None,
        color: "#3D5A80",
        periodo: T("14 – 21 abr. 2026", "Apr 14–21, 2026"),
        contexto: T(
            "La misma app de hábitos, hecha con Flutter. La demo publicada muestra solo la página de presentación.",
            "The same habits app, built with Flutter. The published demo only shows the landing page.",
        ),
        descripcion: T(
            "La misma app de hábitos, hecha con Flutter y el patrón Provider.",
            "The same habits app, built with Flutter and the Provider pattern.",
        ),
        etiquetas: &["Flutter", "Dart", "Provider"],
        destacado: false,
        stack: None,
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "web-quality-test-suite",
        titulo: T("Web Quality Test Suite", "Web Quality Test Suite"),
        repo: Some("web-quality-test-suite"),
        demo: "https://web-quality-test-suite.vercel.app",
        imagen: Some("/projects/web-quality-test-suite.png"),
        imagen_movil: None,
        color: "#0E7490",
        periodo: T("19 mar. – 20 abr. 2026", "Mar 19 – Apr 20, 2026"),
        contexto: T(
            "Prueba contra las APIs reales de SMB Commerce y Retail Inventory, dos de los proyectos de este portafolio.",
            "Runs against the real APIs of SMB Commerce and Retail Inventory, two projects in this portfolio.",
        ),
        descripcion: T(
            "Conjunto de pruebas automatizadas para verificar la calidad de sitios web, con historial y reportes.",
            "Automated test suite to verify the quality of websites, with history and reports.",
        ),
        etiquetas: &["Angular 17", "TypeScript", "Jest", "Chart.js"],
        destacado: false,
        stack: None,
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "kpi-observability-platform",
        titulo: T("KPI Observability Platform", "KPI Observability Platform"),
        repo: Some("kpi-observability-platform"),
        demo: "https://kpi-observability-platform.vercel.app",
        imagen: Some("/projects/kpi-observability-platform.png"),
        imagen_movil: None,
        color: "#9B2C5E",
        periodo: T("19 mar. – 20 abr. 2026", "Mar 19 – Apr 20, 2026"),
        contexto: T(
            "Junta 18 indicadores de negocio y de sistema (ventas, conversión, errores 5xx, tiempo de respuesta) con 30 días de datos.",
            "Gathers 18 business and system indicators (sales, conversion, 5xx errors, response time) with 30 days of data.",
        ),
        descripcion: T(
            "Recolección y visualización de indicadores (KPI) en un panel web y en tableros de Grafana.",
            "Collection and visualization of indicators (KPIs) in a web dashboard and in Grafana boards.",
        ),
        etiquetas: &["Python", "Flask", "PostgreSQL (Neon)", "Grafana"],
        destacado: false,
        stack: Some(3),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "smb-commerce-platform",
        titulo: T("SMB Commerce Platform", "SMB Commerce Platform"),
        repo: Some("smb-commerce-platform"),
        demo: "https://smb-commerce-platform.vercel.app",
        imagen: Some("/projects/smb-commerce-platform.png"),
        imagen_movil: None,
        color: "#2E7D4F",
        periodo: T("18 mar. – 20 abr. 2026", "Mar 18 – Apr 20, 2026"),
        contexto: T(
            "SurtiBolivia, un supermercado en línea ficticio de La Paz: 36 productos con precios en bolivianos y 15 pedidos de ejemplo.",
            "SurtiBolivia, a fictional online supermarket in La Paz: 36 products priced in bolivianos and 15 sample orders.",
        ),
        descripcion: T(
            "Tienda en línea para pequeños negocios con catálogo, carrito, cupones, panel de administración y pagos con Stripe.",
            "Online store for small businesses with catalog, cart, coupons, admin panel and Stripe payments.",
        ),
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "Stripe"],
        destacado: true,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "retail-inventory-platform",
        titulo: T("Retail Inventory Platform", "Retail Inventory Platform"),
        repo: Some("retail-inventory-platform"),
        demo: "https://retail-inventory-platform-gamma.vercel.app",
        imagen: Some("/projects/retail-inventory-platform.png"),
        imagen_movil: None,
        color: "#A85A1B",
        periodo: T("18 mar. – 20 abr. 2026", "Mar 18 – Apr 20, 2026"),
        contexto: T(
            "El inventario del mismo supermercado: comparte base de datos con la tienda, 2.863 unidades en 36 productos.",
            "The inventory of the same supermarket: it shares a database with the store, 2,863 units across 36 products.",
        ),
        descripcion: T(
            "Control de inventario y stock para tiendas, con movimientos, alertas de stock bajo, usuarios y roles.",
            "Inventory and stock control for stores, with movements, low-stock alerts, users and roles.",
        ),
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "NextAuth"],
        destacado: true,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "marketing-content-platform",
        titulo: T("Marketing Content Platform", "Marketing Content Platform"),
        repo: Some("marketing-content-platform"),
        demo: "https://marketing-content-platform-seven.vercel.app",
        imagen: Some("/projects/marketing-content-platform.png"),
        imagen_movil: None,
        color: "#B84A32",
        periodo: T("18 mar. – 6 dic. 2026", "Mar 18 – Dec 6, 2026"),
        contexto: T(
            "Agencia de marketing ficticia: 12 publicaciones, 7 campañas y 15 contactos de ejemplo.",
            "Fictional marketing agency: 12 posts, 7 campaigns and 15 sample contacts.",
        ),
        descripcion: T(
            "Gestión y planificación de contenido para campañas de marketing, con calendario, audiencias y analíticas.",
            "Content management and planning for marketing campaigns, with calendar, audiences and analytics.",
        ),
        etiquetas: &["Next.js 14", "MongoDB", "JWT"],
        destacado: false,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "realtime-ops-dashboard",
        titulo: T("Realtime Ops Dashboard", "Realtime Ops Dashboard"),
        repo: Some("realtime-ops-dashboard"),
        demo: "https://realtime-ops-dashboard.vercel.app",
        imagen: Some("/projects/realtime-ops-dashboard.png"),
        imagen_movil: None,
        color: "#C08A0E",
        periodo: T("18 mar. – 20 abr. 2026", "Mar 18 – Apr 20, 2026"),
        contexto: T(
            "Centro de operaciones ficticio: 30 incidencias con severidad, tiempo de resolución y reglas de alerta.",
            "Fictional operations center: 30 incidents with severity, resolution time and alert rules.",
        ),
        descripcion: T(
            "Panel de operaciones con incidencias, alertas, SLA y gráficos que se actualizan cada 30 segundos.",
            "Operations dashboard with incidents, alerts, SLAs and charts that refresh every 30 seconds.",
        ),
        etiquetas: &["Next.js 14", "MongoDB", "Chart.js"],
        destacado: true,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "collaborative-workboard",
        titulo: T("Collaborative Workboard", "Collaborative Workboard"),
        repo: Some("collaborative-workboard"),
        demo: "https://collaborative-workboard.vercel.app",
        imagen: Some("/projects/collaborative-workboard.png"),
        imagen_movil: None,
        color: "#0F766E",
        periodo: T("18 mar. – 20 abr. 2026", "Mar 18 – Apr 20, 2026"),
        contexto: T(
            "Tablero Kanban de un equipo ficticio, con tareas asignadas por persona y prioridad.",
            "Kanban board for a fictional team, with tasks assigned by person and priority.",
        ),
        descripcion: T(
            "Tablero colaborativo con actualizaciones en vivo entre usuarios.",
            "Collaborative board with live updates between users.",
        ),
        etiquetas: &["Next.js 14", "MongoDB", "Pusher"],
        destacado: false,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
    Proyecto {
        slug: "saas-auth-service",
        titulo: T("SaaS Auth Service", "SaaS Auth Service"),
        repo: Some("saas-auth-service"),
        demo: "https://saas-auth-service.vercel.app",
        imagen: Some("/projects/saas-auth-service.png"),
        imagen_movil: None,
        color: "#8E2B4E",
        periodo: T("18 mar. – 20 abr. 2026", "Mar 18 – Apr 20, 2026"),
        contexto: T(
            "Base de autenticación para un producto SaaS: sesiones, roles y registro de auditoría por organización.",
            "Authentication base for a SaaS product: sessions, roles and an audit log per organization.",
        ),
        descripcion: T(
            "Servicio de autenticación con JWT y control de acceso por roles.",
            "Authentication service with JWT and role-based access control.",
        ),
        etiquetas: &["Next.js 14", "JWT", "Prisma", "PostgreSQL (Neon)"],
        destacado: false,
        stack: Some(1),
        bloques: &[],
        nota: None,
    },
];

// ---------- Experiencia, atención al cliente, habilidades y formación (CV vigente) ----------

pub struct Puesto {
    pub titulo: T,
    pub fecha: T,
    pub puntos: &'static [T],
    pub enlace: Option<Enlace>,
}

pub struct Empresa {
    pub nombre: &'static str,
    pub lugar: &'static str,
    pub periodo: T,
    pub puestos: &'static [Puesto],
}

pub const EXPERIENCIA: &[Empresa] = &[
    Empresa {
        nombre: "Mi Teleférico — Parque de las Culturas",
        lugar: "La Paz, Bolivia",
        periodo: T("Ago. 2024 — Jun. 2026", "Aug 2024 — Jun 2026"),
        puestos: &[
            Puesto {
                titulo: T("Tesista — Sistema de Realidad Mixta", "Thesis Student — Mixed Reality System"),
                fecha: T("Ago. 2024 — Jun. 2026", "Aug 2024 — Jun 2026"),
                puntos: &[
                    T(
                        "Diseñar e implementar una aplicación de realidad mixta con ARCore para el Parque de las Culturas y de la Madre Tierra.",
                        "Design and implement a mixed reality application with ARCore for the Parque de las Culturas y de la Madre Tierra.",
                    ),
                    T(
                        "Documentar el sistema para su entrega como proyecto de grado.",
                        "Document the system for submission as a degree project.",
                    ),
                ],
                enlace: Some(Enlace {
                    texto: T("Ver la app en Google Play", "See the app on Google Play"),
                    url: "https://play.google.com/store/apps/details?id=com.univalle.pedrochacolla",
                }),
            },
            Puesto {
                titulo: T("Practicante — Soporte de Servidores e Infraestructura", "Intern — Server and Infrastructure Support"),
                fecha: T("Ene. 2025 — Ago. 2025", "Jan 2025 — Aug 2025"),
                puntos: &[
                    T("Mantener servidores Linux y administrar servicios de red.", "Maintain Linux servers and manage network services."),
                    T("Monitorear el rendimiento de los servidores con Grafana.", "Monitor server performance with Grafana."),
                ],
                enlace: None,
            },
        ],
    },
    Empresa {
        nombre: "Astrogeomática",
        lugar: "La Paz, Bolivia",
        periodo: T("Jun. 2024 — Dic. 2024", "Jun 2024 — Dec 2024"),
        puestos: &[Puesto {
            titulo: T("Desarrollador Web — Freelance", "Web Developer — Freelance"),
            fecha: T("Jun. 2024 — Dic. 2024", "Jun 2024 — Dec 2024"),
            puntos: &[
                T(
                    "Desplegar y configurar astrogeomatics.com (WordPress, CloudFlare y Nginx).",
                    "Deploy and configure astrogeomatics.com (WordPress, CloudFlare and Nginx).",
                ),
                T("Montar una plataforma Moodle de capacitación interna.", "Set up a Moodle platform for internal training."),
            ],
            enlace: Some(Enlace { texto: T("Ver el sitio", "Visit the site"), url: "https://astrogeomatics.com/" }),
        }],
    },
    Empresa {
        nombre: "Centro Boliviano Americano (CBA)",
        lugar: "La Paz, Bolivia",
        periodo: T("Feb. 2024 — May. 2024", "Feb 2024 — May 2024"),
        puestos: &[Puesto {
            titulo: T("Practicante — Desarrollador Web", "Intern — Web Developer"),
            fecha: T("Feb. 2024 — May. 2024", "Feb 2024 — May 2024"),
            puntos: &[
                T(
                    "Desarrollar una plataforma de control de acceso con Angular y .NET Core.",
                    "Develop an access control platform with Angular and .NET Core.",
                ),
                T(
                    "Implementar Entity Framework, JWT, gestión de roles y auditoría.",
                    "Implement Entity Framework, JWT, role management and auditing.",
                ),
            ],
            enlace: None,
        }],
    },
    Empresa {
        nombre: "Universidad Privada del Valle (Univalle)",
        lugar: "La Paz, Bolivia",
        periodo: T("2022 — Ene. 2024", "2022 — Jan 2024"),
        puestos: &[Puesto {
            titulo: T("Auxiliar de Docencia — Lógica y Programación", "Teaching Assistant — Logic and Programming"),
            fecha: T("2022 — Ene. 2024", "2022 — Jan 2024"),
            puntos: &[
                T("Dictar clases prácticas y diseñar evaluaciones.", "Teach practical classes and design assessments."),
                T(
                    "Dar tutoría individual a estudiantes de primer año de Ingeniería de Sistemas.",
                    "Tutor first-year Systems Engineering students one on one.",
                ),
            ],
            enlace: None,
        }],
    },
];

pub const ATENCION: &[(&str, T)] = &[
    ("Internet Argos", T("2021 — 2023", "2021 — 2023")),
    ("Internet Marvel", T("2019 — 2021", "2019 — 2021")),
];

pub const HABILIDADES: &[(T, &[T])] = &[
    (
        T("Frontend", "Frontend"),
        &[
            T("TypeScript", "TypeScript"),
            T("JavaScript", "JavaScript"),
            T("Next.js", "Next.js"),
            T("Angular", "Angular"),
            T("Vue 3", "Vue 3"),
            T("HTML5", "HTML5"),
            T("CSS3", "CSS3"),
            T("Tailwind CSS", "Tailwind CSS"),
            T("Astro", "Astro"),
        ],
    ),
    (T("Backend", "Backend"), &[T(".NET Core / C#", ".NET Core / C#"), T("Python (básico)", "Python (basic)")]),
    (T("Bases de datos", "Databases"), &[T("MongoDB", "MongoDB"), T("SQL (en formación)", "SQL (learning)")]),
    (T("ORM", "ORM"), &[T("Entity Framework", "Entity Framework"), T("Prisma", "Prisma"), T("TypeORM", "TypeORM")]),
    (T("Realidad mixta y móvil", "Mixed reality and mobile"), &[T("ARCore", "ARCore"), T("Flutter", "Flutter")]),
    (
        T("DevOps e infraestructura", "DevOps and infrastructure"),
        &[
            T("Git", "Git"),
            T("Linux", "Linux"),
            T("Nginx", "Nginx"),
            T("Grafana", "Grafana"),
            T("Vercel", "Vercel"),
            T("Neon", "Neon"),
            T("VPS", "VPS"),
        ],
    ),
    (T("Testing", "Testing"), &[T("Jest", "Jest"), T("Jasmine", "Jasmine"), T("Karma", "Karma")]),
    (T("Arquitectura", "Architecture"), &[T("MVC", "MVC"), T("API REST", "REST API"), T("WebSockets", "WebSockets")]),
    (
        T("Herramientas", "Tools"),
        &[
            T("VSCode", "VSCode"),
            T("Visual Studio 2022", "Visual Studio 2022"),
            T("Swagger/OpenAPI", "Swagger/OpenAPI"),
            T("Figma", "Figma"),
            T("WordPress", "WordPress"),
            T("Moodle", "Moodle"),
            T("CloudFlare", "CloudFlare"),
            T("Scrum", "Scrum"),
        ],
    ),
    (
        T("IA", "AI"),
        &[
            T("Google Gemini", "Google Gemini"),
            T("Claude", "Claude"),
            T("OpenCode", "OpenCode"),
            T("GitHub Copilot", "GitHub Copilot"),
            T("Midjourney", "Midjourney"),
            T("DALL·E", "DALL·E"),
            T("Leonardo AI", "Leonardo AI"),
        ],
    ),
];

pub const EDUCACION: &[(T, T, T)] = &[
    (
        T("Universidad Privada del Valle (Univalle)", "Universidad Privada del Valle (Univalle)"),
        T("Egresado en Ingeniería de Sistemas", "Systems Engineering graduate"),
        T("2019 — 2025", "2019 — 2025"),
    ),
    (
        T("Centro Boliviano Americano (CBA)", "Centro Boliviano Americano (CBA)"),
        T("Inglés, nivel intermedio", "English, intermediate level"),
        T("2019 — 2025", "2019 — 2025"),
    ),
];

pub const CERTIFICACIONES: &[(T, T, T)] = &[
    (
        T("CCNA 1 y 2 — Cisco Networking Academy", "CCNA 1 and 2 — Cisco Networking Academy"),
        T("Redes y fundamentos de networking", "Networking fundamentals"),
        T("Nov. 2023", "Nov 2023"),
    ),
    (
        T("Scrum y Metodologías Ágiles", "Scrum and Agile Methodologies"),
        T("Meetup con certificado", "Meetup with certificate"),
        T("2023", "2023"),
    ),
    (
        T("Comunidad Ubuntu Linux — La Paz", "Ubuntu Linux Community — La Paz"),
        T("Instalación y soporte a usuarios", "Installation and user support"),
        T("2023 — Presente", "2023 — Present"),
    ),
];

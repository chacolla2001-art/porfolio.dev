//! Contenido del portafolio. Todo sale del CV vigente y de los repositorios reales:
//! nada de aquí se inventa. Para cambiar un texto, se edita aquí y se regenera con `cargo run`.

pub const GH: &str = "https://github.com/chacolla2001-art/";
pub const CORREO: &str = "chacolla43@gmail.com";
pub const WHATSAPP: &str = "https://wa.me/59176591390";
pub const LINKEDIN: &str = "https://linkedin.com/in/pedro-chacolla-b18918359";
pub const GITHUB: &str = "https://github.com/chacolla2001-art";
pub const APP_PAQUETERIA: &str = "https://punto-de-recojo.vercel.app";

// ---------- Enfoque: 3 full stacks y 3 gestores de bases de datos ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Estado {
    EnUso,
    EnConstruccion,
}

impl Estado {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Estado::EnUso => "En uso",
            Estado::EnConstruccion => "En construcción",
        }
    }
}

pub struct Enlace {
    pub texto: &'static str,
    pub url: &'static str,
}

pub struct Stack {
    pub numero: &'static str,
    pub nombre: &'static str,
    pub capas: &'static [(&'static str, &'static str)],
    pub estado: Estado,
    pub motivo: &'static str,
    pub proyectos: &'static [Enlace],
    pub siguiente: Option<&'static str>,
}

pub const STACKS: &[Stack] = &[
    Stack {
        numero: "01",
        nombre: "TypeScript: Next.js y Node.js",
        capas: &[
            ("Interfaz", "React · Next.js · Tailwind CSS"),
            ("Servidor", "Node.js · TypeScript · Prisma · NextAuth"),
            ("Datos", "PostgreSQL"),
        ],
        estado: Estado::EnUso,
        motivo: "React, TypeScript y Node.js son lo que más piden las ofertas full stack, sobre todo las remotas.",
        proyectos: &[
            Enlace { texto: "Novatech RRHH", url: "https://novatech-rrhh.vercel.app" },
            Enlace { texto: "SMB Commerce", url: "https://smb-commerce-platform.vercel.app" },
            Enlace { texto: "Retail Inventory", url: "https://retail-inventory-platform-gamma.vercel.app" },
            Enlace { texto: "SaaS Auth Service", url: "https://saas-auth-service.vercel.app" },
        ],
        siguiente: None,
    },
    Stack {
        numero: "02",
        nombre: "Java: Spring Boot",
        capas: &[
            ("Interfaz", "HTML, CSS y JavaScript hoy; Angular a continuación"),
            ("Servidor", "Java 21 · Spring Boot 3 · Spring Data JPA · Hibernate"),
            ("Datos", "PostgreSQL (H2 en las pruebas)"),
        ],
        estado: Estado::EnConstruccion,
        motivo: "Java es de los lenguajes más presentes en las ofertas de backend, y Spring Boot es su estándar en las empresas.",
        proyectos: &[Enlace { texto: "Inventario con Spring Boot", url: "https://github.com/chacolla2001-art/inventario-spring" }],
        siguiente: Some("Rehacer la interfaz con Angular sobre la API que ya existe y sumar pruebas contra una base real."),
    },
    Stack {
        numero: "03",
        nombre: "Python: FastAPI",
        capas: &[
            ("Interfaz", "React (a continuación)"),
            ("Servidor", "Python 3.12 · FastAPI · SQLAlchemy 2 · Pydantic · pytest"),
            ("Datos", "PostgreSQL (SQLite en las pruebas)"),
        ],
        estado: Estado::EnConstruccion,
        motivo: "Python aparece en cerca de la mitad de las ofertas de tecnología, y FastAPI es de los frameworks que más crecen en ellas.",
        proyectos: &[
            Enlace { texto: "Billetera API", url: "https://github.com/chacolla2001-art/billetera-api" },
            Enlace { texto: "KPI Observability", url: "https://kpi-observability-platform.vercel.app" },
        ],
        siguiente: Some("Hacer la interfaz en React para la Billetera API y publicarla con demo."),
    },
];

pub struct BaseDatos {
    pub nombre: &'static str,
    pub estado: Estado,
    pub motivo: &'static str,
    pub evidencia: &'static str,
    pub siguiente: Option<&'static str>,
}

pub const BASES: &[BaseDatos] = &[
    BaseDatos {
        nombre: "PostgreSQL",
        estado: Estado::EnUso,
        motivo: "La base más usada y mejor valorada por los desarrolladores, y de las primeras en ofertas de empleo.",
        evidencia: "Neon en Novatech, SMB, Retail, SaaS Auth y KPI; Supabase en Punto de recojo.",
        siguiente: None,
    },
    BaseDatos {
        nombre: "MySQL",
        estado: Estado::EnConstruccion,
        motivo: "Entre las bases más extendidas del mundo y la que más se aprende al empezar.",
        evidencia: "Aún sin proyecto publicado.",
        siguiente: Some("Correr el inventario de Spring Boot sobre MySQL, con pruebas."),
    },
    BaseDatos {
        nombre: "SQL Server",
        estado: Estado::EnConstruccion,
        motivo: "Muy presente en ofertas de empleo de empresas y en el mundo .NET.",
        evidencia: "Aún sin proyecto publicado.",
        siguiente: Some("Correr la Billetera API sobre SQL Server, con pruebas."),
    },
];

pub const OTRAS_BASES: &str = "También he trabajado con MongoDB (Marketing Content, Realtime Ops y Collaborative Workboard).";

// ---------- Proyectos ----------

pub struct Proyecto {
    pub titulo: &'static str,
    pub repo: &'static str,
    pub demo: &'static str,
    pub imagen: Option<&'static str>,
    pub color: &'static str,
    pub periodo: &'static str,
    pub contexto: &'static str,
    pub descripcion: &'static str,
    pub etiquetas: &'static [&'static str],
    pub destacado: bool,
}

// Fechas: primer y último commit del repositorio. Las empresas de los datos de ejemplo
// (SurtiBolivia, NovaTech, OpsBoard) son ficticias.
pub const PROYECTOS: &[Proyecto] = &[
    Proyecto {
        titulo: "Novatech RRHH",
        repo: "novatech-rrhh",
        demo: "https://novatech-rrhh.vercel.app",
        imagen: Some("/projects/novatech-rrhh.png"),
        color: "#1F5F8B",
        periodo: "15 – 20 abr. 2026",
        contexto: "Recursos humanos de una empresa de servicios ficticia en La Paz: 20 empleados en 9 departamentos, planilla en bolivianos.",
        descripcion: "Sistema de recursos humanos para gestionar empleados, asistencia, permisos, planilla, contratos y reportes.",
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "NextAuth"],
        destacado: true,
    },
    Proyecto {
        titulo: "Novatech Contabilidad",
        repo: "novatech-contabilidad",
        demo: "https://novatech-contabilidad.vercel.app",
        imagen: Some("/projects/novatech-contabilidad.png"),
        color: "#24426B",
        periodo: "15 – 20 abr. 2026",
        contexto: "Contabilidad de la misma empresa ficticia: plan de cuentas, libros y facturación con montos en bolivianos.",
        descripcion: "Módulo contable para registrar ingresos y egresos, asientos, libro diario y mayor, facturas y reportes.",
        etiquetas: &["Nuxt 4", "Vue 3", "Prisma", "PostgreSQL (Neon)", "Chart.js"],
        destacado: false,
    },
    Proyecto {
        titulo: "Habit Tracker React Native",
        repo: "habit-tracker-reactnative",
        demo: "https://habit-tracker-reactnative.vercel.app",
        imagen: Some("/projects/habit-tracker-reactnative.png"),
        color: "#B8731F",
        periodo: "14 – 20 abr. 2026",
        contexto: "App personal que guarda los datos en el propio dispositivo; la versión web se genera con Expo.",
        descripcion: "App móvil para registrar y seguir hábitos diarios, con racha, calendario, logros y estadísticas.",
        etiquetas: &["React Native", "Expo", "TypeScript"],
        destacado: false,
    },
    Proyecto {
        titulo: "Habit Tracker Flutter",
        repo: "habit-tracker-flutter",
        demo: "https://habit-tracker-flutter-rho.vercel.app",
        imagen: None,
        color: "#3D5A80",
        periodo: "14 – 21 abr. 2026",
        contexto: "La misma app de hábitos, hecha con Flutter. La demo publicada muestra solo la página de presentación.",
        descripcion: "La misma app de hábitos, hecha con Flutter y el patrón Provider.",
        etiquetas: &["Flutter", "Dart", "Provider"],
        destacado: false,
    },
    Proyecto {
        titulo: "Web Quality Test Suite",
        repo: "web-quality-test-suite",
        demo: "https://web-quality-test-suite.vercel.app",
        imagen: Some("/projects/web-quality-test-suite.png"),
        color: "#0E7490",
        periodo: "19 mar. – 20 abr. 2026",
        contexto: "Prueba contra las APIs reales de SMB Commerce y Retail Inventory, dos de los proyectos de este portafolio.",
        descripcion: "Conjunto de pruebas automatizadas para verificar la calidad de sitios web, con historial y reportes.",
        etiquetas: &["Angular 17", "TypeScript", "Jest", "Chart.js"],
        destacado: false,
    },
    Proyecto {
        titulo: "KPI Observability Platform",
        repo: "kpi-observability-platform",
        demo: "https://kpi-observability-platform.vercel.app",
        imagen: Some("/projects/kpi-observability-platform.png"),
        color: "#9B2C5E",
        periodo: "19 mar. – 20 abr. 2026",
        contexto: "Junta 18 indicadores de negocio y de sistema (ventas, conversión, errores 5xx, tiempo de respuesta) con 30 días de datos.",
        descripcion: "Recolección y visualización de indicadores (KPI) en un panel web y en tableros de Grafana.",
        etiquetas: &["Python", "Flask", "PostgreSQL (Neon)", "Grafana"],
        destacado: false,
    },
    Proyecto {
        titulo: "SMB Commerce Platform",
        repo: "smb-commerce-platform",
        demo: "https://smb-commerce-platform.vercel.app",
        imagen: Some("/projects/smb-commerce-platform.png"),
        color: "#2E7D4F",
        periodo: "18 mar. – 20 abr. 2026",
        contexto: "SurtiBolivia, un supermercado en línea ficticio de La Paz: 36 productos con precios en bolivianos y 15 pedidos de ejemplo.",
        descripcion: "Tienda en línea para pequeños negocios con catálogo, carrito, cupones, panel de administración y pagos con Stripe.",
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "Stripe"],
        destacado: true,
    },
    Proyecto {
        titulo: "Retail Inventory Platform",
        repo: "retail-inventory-platform",
        demo: "https://retail-inventory-platform-gamma.vercel.app",
        imagen: Some("/projects/retail-inventory-platform.png"),
        color: "#A85A1B",
        periodo: "18 mar. – 20 abr. 2026",
        contexto: "El inventario del mismo supermercado: comparte base de datos con la tienda, 2.863 unidades en 36 productos.",
        descripcion: "Control de inventario y stock para tiendas, con movimientos, alertas de stock bajo, usuarios y roles.",
        etiquetas: &["Next.js 14", "Prisma", "PostgreSQL (Neon)", "NextAuth"],
        destacado: true,
    },
    Proyecto {
        titulo: "Marketing Content Platform",
        repo: "marketing-content-platform",
        demo: "https://marketing-content-platform-seven.vercel.app",
        imagen: Some("/projects/marketing-content-platform.png"),
        color: "#B84A32",
        periodo: "18 mar. – 6 dic. 2026",
        contexto: "Agencia de marketing ficticia: 12 publicaciones, 7 campañas y 15 contactos de ejemplo.",
        descripcion: "Gestión y planificación de contenido para campañas de marketing, con calendario, audiencias y analíticas.",
        etiquetas: &["Next.js 14", "MongoDB", "JWT"],
        destacado: false,
    },
    Proyecto {
        titulo: "Realtime Ops Dashboard",
        repo: "realtime-ops-dashboard",
        demo: "https://realtime-ops-dashboard.vercel.app",
        imagen: Some("/projects/realtime-ops-dashboard.png"),
        color: "#C08A0E",
        periodo: "18 mar. – 20 abr. 2026",
        contexto: "Centro de operaciones ficticio: 30 incidencias con severidad, tiempo de resolución y reglas de alerta.",
        descripcion: "Panel de operaciones con incidencias, alertas, SLA y gráficos que se actualizan cada 30 segundos.",
        etiquetas: &["Next.js 14", "MongoDB", "Chart.js"],
        destacado: true,
    },
    Proyecto {
        titulo: "Collaborative Workboard",
        repo: "collaborative-workboard",
        demo: "https://collaborative-workboard.vercel.app",
        imagen: Some("/projects/collaborative-workboard.png"),
        color: "#0F766E",
        periodo: "18 mar. – 20 abr. 2026",
        contexto: "Tablero Kanban de un equipo ficticio, con tareas asignadas por persona y prioridad.",
        descripcion: "Tablero colaborativo con actualizaciones en vivo entre usuarios.",
        etiquetas: &["Next.js 14", "MongoDB", "Pusher"],
        destacado: false,
    },
    Proyecto {
        titulo: "SaaS Auth Service",
        repo: "saas-auth-service",
        demo: "https://saas-auth-service.vercel.app",
        imagen: Some("/projects/saas-auth-service.png"),
        color: "#8E2B4E",
        periodo: "18 mar. – 20 abr. 2026",
        contexto: "Base de autenticación para un producto SaaS: sesiones, roles y registro de auditoría por organización.",
        descripcion: "Servicio de autenticación con JWT y control de acceso por roles.",
        etiquetas: &["Next.js 14", "JWT", "Prisma", "PostgreSQL (Neon)"],
        destacado: false,
    },
];

// ---------- Proyecto destacado: Punto de recojo ----------

pub const BLOQUES_PAQUETERIA: &[(&str, &str)] = &[
    (
        "El problema",
        "Un punto de recojo recibe paquetes de vendedores en línea para entregarlos a sus compradores. Llevar eso en cuadernos y chats hace que se pierdan códigos, cobros y fotos.",
    ),
    (
        "Lo que hace",
        "La paquetería registra cada paquete con fotos y un código de 5 caracteres, avisa por WhatsApp, lo traslada entre sucursales, lo entrega y cobra. Lleva la caja del día y el saldo de cada vendedor. El cliente ve desde su celular sus paquetes y el código para recogerlos.",
    ),
    (
        "Cómo está hecho",
        "JavaScript sin dependencias ni paso de compilación, con Supabase (base de datos, cuentas y fotos) y publicación automática en Vercel. Un cliente solo ve un paquete si el código y su celular coinciden. Tema claro y oscuro con contraste verificado.",
    ),
];

pub const ETIQUETAS_PAQUETERIA: &[&str] = &["JavaScript", "Supabase", "PostgreSQL", "Vercel", "PWA móvil"];

// ---------- Experiencia, atención al cliente, habilidades y formación (CV vigente) ----------

pub struct Puesto {
    pub titulo: &'static str,
    pub fecha: &'static str,
    pub puntos: &'static [&'static str],
    pub enlace: Option<Enlace>,
}

pub struct Empresa {
    pub nombre: &'static str,
    pub lugar: &'static str,
    pub periodo: &'static str,
    pub puestos: &'static [Puesto],
}

pub const EXPERIENCIA: &[Empresa] = &[
    Empresa {
        nombre: "Mi Teleférico — Parque de las Culturas",
        lugar: "La Paz, Bolivia",
        periodo: "Ago. 2024 — Jun. 2026",
        puestos: &[
            Puesto {
                titulo: "Tesista — Sistema de Realidad Mixta",
                fecha: "Ago. 2024 — Jun. 2026",
                puntos: &[
                    "Diseñar e implementar una aplicación de realidad mixta con ARCore para el Parque de las Culturas y de la Madre Tierra.",
                    "Documentar el sistema para su entrega como proyecto de grado.",
                ],
                enlace: Some(Enlace { texto: "Ver la app en Google Play", url: "https://play.google.com/store/apps/details?id=com.univalle.pedrochacolla" }),
            },
            Puesto {
                titulo: "Practicante — Soporte de Servidores e Infraestructura",
                fecha: "Ene. 2025 — Ago. 2025",
                puntos: &[
                    "Mantener servidores Linux y administrar servicios de red.",
                    "Monitorear el rendimiento de los servidores con Grafana.",
                ],
                enlace: None,
            },
        ],
    },
    Empresa {
        nombre: "Astrogeomática",
        lugar: "La Paz, Bolivia",
        periodo: "Jun. 2024 — Dic. 2024",
        puestos: &[Puesto {
            titulo: "Desarrollador Web — Freelance",
            fecha: "Jun. 2024 — Dic. 2024",
            puntos: &[
                "Desplegar y configurar astrogeomatics.com (WordPress, CloudFlare y Nginx).",
                "Montar una plataforma Moodle de capacitación interna.",
            ],
            enlace: Some(Enlace { texto: "Ver el sitio", url: "https://astrogeomatics.com/" }),
        }],
    },
    Empresa {
        nombre: "Centro Boliviano Americano (CBA)",
        lugar: "La Paz, Bolivia",
        periodo: "Feb. 2024 — May. 2024",
        puestos: &[Puesto {
            titulo: "Practicante — Desarrollador Web",
            fecha: "Feb. 2024 — May. 2024",
            puntos: &[
                "Desarrollar una plataforma de control de acceso con Angular y .NET Core.",
                "Implementar Entity Framework, JWT, gestión de roles y auditoría.",
            ],
            enlace: None,
        }],
    },
    Empresa {
        nombre: "Universidad Privada del Valle (Univalle)",
        lugar: "La Paz, Bolivia",
        periodo: "2022 — Ene. 2024",
        puestos: &[Puesto {
            titulo: "Auxiliar de Docencia — Lógica y Programación",
            fecha: "2022 — Ene. 2024",
            puntos: &[
                "Dictar clases prácticas y diseñar evaluaciones.",
                "Dar tutoría individual a estudiantes de primer año de Ingeniería de Sistemas.",
            ],
            enlace: None,
        }],
    },
];

pub const ATENCION: &[(&str, &str)] = &[("Internet Argos", "2021 — 2023"), ("Internet Marvel", "2019 — 2021")];

pub const HABILIDADES: &[(&str, &[&str])] = &[
    ("Frontend", &["TypeScript", "JavaScript", "Next.js", "Angular", "Vue 3", "HTML5", "CSS3", "Tailwind CSS", "Astro"]),
    ("Backend", &[".NET Core / C#", "Python (básico)"]),
    ("Bases de datos", &["MongoDB", "SQL (en formación)"]),
    ("ORM", &["Entity Framework", "Prisma", "TypeORM"]),
    ("Realidad mixta y móvil", &["ARCore", "Flutter"]),
    ("DevOps e infraestructura", &["Git", "Linux", "Nginx", "Grafana", "Vercel", "Neon", "VPS"]),
    ("Testing", &["Jest", "Jasmine", "Karma"]),
    ("Arquitectura", &["MVC", "API REST", "WebSockets"]),
    ("Herramientas", &["VSCode", "Visual Studio 2022", "Swagger/OpenAPI", "Figma", "WordPress", "Moodle", "CloudFlare", "Scrum"]),
    ("IA", &["Google Gemini", "Claude", "OpenCode", "GitHub Copilot", "Midjourney", "DALL·E", "Leonardo AI"]),
];

pub const EDUCACION: &[(&str, &str, &str)] = &[
    ("Universidad Privada del Valle (Univalle)", "Egresado en Ingeniería de Sistemas", "2019 — 2025"),
    ("Centro Boliviano Americano (CBA)", "Inglés, nivel intermedio", "2019 — 2025"),
];

pub const CERTIFICACIONES: &[(&str, &str, &str)] = &[
    ("CCNA 1 y 2 — Cisco Networking Academy", "Redes y fundamentos de networking", "Nov. 2023"),
    ("Scrum y Metodologías Ágiles", "Meetup con certificado", "2023"),
    ("Comunidad Ubuntu Linux — La Paz", "Instalación y soporte a usuarios", "2023 — Presente"),
];

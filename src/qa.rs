//! Control de calidad de cada proyecto: plan, casos de prueba y errores reportados.
//!
//! Solo se escribe aquí lo comprobado: un caso «pasa» porque lo cubre una prueba
//! automática o se ejecutó a mano, y un error se publica si se pudo reproducir.
//! Los fallos de seguridad no se publican mientras la demo siga expuesta.

use crate::datos::T;

#[derive(Clone, Copy, PartialEq)]
pub enum Grave {
    Critico,
    Alto,
    Medio,
    Bajo,
}

impl Grave {
    pub fn nombre(self) -> T {
        match self {
            Grave::Critico => T("Crítico", "Critical"),
            Grave::Alto => T("Alto", "High"),
            Grave::Medio => T("Medio", "Medium"),
            Grave::Bajo => T("Bajo", "Low"),
        }
    }

    /// Nombre de la prioridad en Jira.
    fn jira(self) -> &'static str {
        match self {
            Grave::Critico => "Highest",
            Grave::Alto => "High",
            Grave::Medio => "Medium",
            Grave::Bajo => "Low",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Estado {
    /// Pasa: lo cubre una prueba automática.
    Auto,
    /// Pasa: se ejecutó a mano.
    Manual,
    /// Falla: identificador del error reportado.
    Falla(&'static str),
}

pub struct Caso {
    pub accion: T,
    pub esperado: T,
    pub estado: Estado,
}

pub struct Fallo {
    pub id: &'static str,
    pub grave: Grave,
    pub titulo: T,
    pub pasos: &'static [T],
    pub esperado: T,
    pub obtenido: T,
    pub sugerencia: T,
}

pub struct Qa {
    /// El mismo `slug` que en `PROYECTOS`.
    pub slug: &'static str,
    /// Nombre del archivo CSV que se genera en `dist/qa/`.
    pub csv: &'static str,
    /// Cantidad de pruebas automáticas y sobre qué son.
    pub automaticas: u32,
    pub sobre: T,
    /// Página del repositorio que explica cómo correrlas, si es público.
    pub codigo: Option<&'static str>,
    pub extra: Option<(T, &'static str)>,
    pub plan: &'static [(T, T)],
    pub casos: &'static [Caso],
    pub fallos: &'static [Fallo],
}

pub const FECHA: T = T("27 de diciembre de 2026", "December 27, 2026");

pub fn de(slug: &str) -> Option<&'static Qa> {
    QA.iter().find(|q| q.slug == slug)
}

/// Los errores de un proyecto en un CSV (en inglés) que Jira puede importar.
pub fn csv(q: &Qa) -> String {
    let campo = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut o = String::from("Summary,Issue Type,Priority,Description\n");
    for f in q.fallos {
        let mut d = String::from("Steps:\n");
        for (i, p) in f.pasos.iter().enumerate() {
            d.push_str(&format!("{}. {}\n", i + 1, p.1));
        }
        d.push_str(&format!("\nExpected: {}\nActual: {}\nSuggestion: {}", f.esperado.1, f.obtenido.1, f.sugerencia.1));
        o.push_str(&format!("{},Bug,{},{}\n", campo(&format!("{} {}", f.id, f.titulo.1)), f.grave.jira(), campo(&d)));
    }
    o
}

pub const QA: &[Qa] = &[ENCOMIENDA, PLANILLA, SURTI];

// ---------- EncomiendaSegura ----------

const ENCOMIENDA: Qa = Qa {
    slug: "punto-de-recojo",
    csv: "encomiendasegura-bugs-jira.csv",
    automaticas: 36,
    sobre: T(
        "Con node:test, sobre los cálculos de cobro, la búsqueda, los avisos y los permisos en modo local. El repositorio es privado.",
        "With node:test, covering charges, search, notices and permissions in local mode. The repository is private.",
    ),
    codigo: None,
    extra: None,
    plan: &[
        (T("Alcance", "Scope"), T("Registro, avisos, entrega, cobro, caja del día y vista del cliente.", "Registration, notices, handover, payment, daily cash and customer view.")),
        (T("Fuera de alcance", "Out of scope"), T("El envío real por WhatsApp (se revisa el enlace que se genera), la impresión en papel y la carga.", "Actual WhatsApp delivery (the generated link is checked), printing on paper and load testing.")),
        (T("Enfoque", "Approach"), T("Recorrido como paquetería y como cliente, casos límite en los formularios y pruebas automáticas.", "Walkthrough as staff and as customer, edge cases in forms and automated tests.")),
        (T("Entornos", "Environments"), T("Chrome, en computadora y con pantalla de celular (375 px), en modo local con datos de ejemplo.", "Chrome, desktop and phone width (375 px), in local mode with sample data.")),
        (T("Riesgos", "Risks"), T("Cobrar mal, avisar a otro número y que un cliente vea paquetes ajenos.", "Charging the wrong amount, notifying the wrong number and a customer seeing other people's packages.")),
        (T("Criterio de salida", "Exit criteria"), T("Registrar, avisar, entregar y cerrar caja funciona, y no quedan errores críticos ni altos.", "Register, notify, hand over and close the day work, with no critical or high bugs left.")),
    ],
    casos: &[
        Caso { accion: T("Registrar un paquete", "Register a package"), esperado: T("genera un código y prepara el aviso.", "it creates a code and prepares the notice."), estado: Estado::Manual },
        Caso { accion: T("Entregar un paquete", "Hand over a package"), esperado: T("aparece en la caja del día.", "it shows up in the daily cash."), estado: Estado::Manual },
        Caso { accion: T("Exportar la caja", "Export the daily cash"), esperado: T("el archivo trae las entregas del día.", "the file lists the day's handovers."), estado: Estado::Manual },
        Caso { accion: T("Recoger dentro de los días gratis", "Collect within the free days"), esperado: T("no se cobra recargo.", "no storage fee is charged."), estado: Estado::Auto },
        Caso { accion: T("Pasar los días gratis", "Go past the free days"), esperado: T("se cobra por cada día adicional.", "each extra day is charged."), estado: Estado::Auto },
        Caso { accion: T("Tarifa a cargo del vendedor", "Fee paid by the seller"), esperado: T("al comprador solo se le cobra el producto.", "the buyer only pays for the product."), estado: Estado::Auto },
        Caso { accion: T("Escribir montos negativos o texto", "Enter negative amounts or text"), esperado: T("no se aceptan.", "they are not accepted."), estado: Estado::Auto },
        Caso { accion: T("Buscar sin tildes ni mayúsculas", "Search without accents or capitals"), esperado: T("encuentra el paquete.", "the package is found."), estado: Estado::Auto },
        Caso { accion: T("Entrar como cliente", "Sign in as a customer"), esperado: T("ve solo sus paquetes.", "only their own packages are visible."), estado: Estado::Auto },
        Caso { accion: T("Un cliente intenta registrar o modificar", "A customer tries to register or edit"), esperado: T("no puede.", "it is not allowed."), estado: Estado::Auto },
        Caso { accion: T("Reclamar el código de otro celular", "Claim a code that belongs to another phone"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Auto },
        Caso { accion: T("Registrar un celular con un dígito de más", "Register a phone number with one digit too many"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Falla("ES-01") },
        Caso { accion: T("Entregar desde un celular", "Hand over from a phone"), esperado: T("el botón se ve sin deslizar de lado.", "the button is visible without scrolling sideways."), estado: Estado::Falla("ES-03") },
        Caso { accion: T("Pulsar Atrás en el navegador", "Press Back in the browser"), esperado: T("vuelve a la pantalla anterior.", "it returns to the previous screen."), estado: Estado::Falla("ES-04") },
    ],
    fallos: &[
        Fallo {
            id: "ES-01",
            grave: Grave::Alto,
            titulo: T("Se acepta un celular con un dígito de más y el aviso va a otro número", "A phone number with an extra digit is accepted and the notice goes to another number"),
            pasos: &[
                T("Entrar como paquetería y abrir «Registrar».", "Sign in as staff and open “Registrar” (register)."),
                T("Escribir 10 dígitos en el celular, por ejemplo 7654321099, y guardar.", "Type 10 digits as the phone number, for example 7654321099, and save."),
                T("Pulsar «Enviar aviso por WhatsApp».", "Click “Enviar aviso por WhatsApp” (send WhatsApp notice)."),
            ],
            esperado: T("un aviso de que el celular debe tener 8 dígitos.", "a warning that the phone number must have 8 digits."),
            obtenido: T("se guarda, y el enlace de WhatsApp usa esos 10 dígitos sin el código de Bolivia (591).", "it is saved, and the WhatsApp link uses those 10 digits without Bolivia's country code (591)."),
            sugerencia: T("exigir 8 dígitos, o 11 si empieza con 591.", "require 8 digits, or 11 when it starts with 591."),
        },
        Fallo {
            id: "ES-02",
            grave: Grave::Medio,
            titulo: T("Un paquete registrado con un dato equivocado no se puede corregir", "A package registered with a wrong value cannot be corrected"),
            pasos: &[
                T("Registrar un paquete con el celular o el monto mal escritos.", "Register a package with a mistyped phone number or amount."),
                T("Abrir su ficha desde «Pendientes».", "Open its detail sheet from “Pendientes” (pending)."),
            ],
            esperado: T("una opción para corregir los datos.", "an option to correct the data."),
            obtenido: T("solo se puede entregar, devolver, avisar, imprimir o agregar fotos.", "it can only be handed over, returned, notified, printed or given photos."),
            sugerencia: T("agregar «Corregir datos» y dejar el cambio en el historial.", "add an “Edit details” action and record the change in the history."),
        },
        Fallo {
            id: "ES-03",
            grave: Grave::Medio,
            titulo: T("En el celular, «Avisar» y «Entregar» quedan fuera de la pantalla", "On a phone, the notify and hand-over buttons are off screen"),
            pasos: &[
                T("Entrar como paquetería con una pantalla de 375 px de ancho.", "Sign in as staff on a 375 px wide screen."),
                T("Mirar la lista de «Pendientes».", "Look at the “Pendientes” (pending) list."),
            ],
            esperado: T("las acciones de cada paquete a la vista.", "each package's actions in view."),
            obtenido: T("la tabla mide más del doble que la pantalla y hay que deslizarla de lado.", "the table is more than twice as wide as the screen and has to be scrolled sideways."),
            sugerencia: T("en pantallas angostas, ocultar columnas o pasar las acciones debajo del nombre.", "on narrow screens, hide columns or move the actions below the name."),
        },
        Fallo {
            id: "ES-04",
            grave: Grave::Medio,
            titulo: T("El botón Atrás del navegador sale de la aplicación", "The browser's Back button leaves the app"),
            pasos: &[
                T("Entrar y abrir «Caja» desde el menú.", "Sign in and open “Caja” (cash) from the menu."),
                T("Pulsar Atrás en el navegador.", "Press the browser's Back button."),
            ],
            esperado: T("volver a la pantalla anterior.", "to return to the previous screen."),
            obtenido: T("la aplicación no registra el cambio de pantalla en el historial, así que Atrás abandona el sitio; al recargar, vuelve a «Pendientes».", "screen changes are not added to the history, so Back leaves the site; reloading returns to “Pendientes”."),
            sugerencia: T("guardar la pantalla actual en la dirección.", "keep the current screen in the URL."),
        },
        Fallo {
            id: "ES-05",
            grave: Grave::Bajo,
            titulo: T("Al cambiar de pestaña se borra lo escrito en «Registrar»", "Switching tabs clears what was typed in the register form"),
            pasos: &[
                T("Abrir «Registrar» y llenar vendedor, nombre y celular.", "Open the register form and fill in seller, name and phone."),
                T("Ir a «Pendientes» sin guardar y volver.", "Go to “Pendientes” without saving and come back."),
            ],
            esperado: T("los datos siguen ahí, o se pide confirmar antes de perderlos.", "the data is still there, or a confirmation is asked before losing it."),
            obtenido: T("el formulario aparece vacío.", "the form is empty."),
            sugerencia: T("conservar el borrador mientras no se guarde.", "keep the draft until it is saved."),
        },
    ],
};

// ---------- PlanillaAndina ----------

const PLANILLA: Qa = Qa {
    slug: "novatech-rrhh",
    csv: "planillaandina-bugs-jira.csv",
    automaticas: 59,
    sobre: T(
        "Con Jest, sobre el acceso, la API y los cálculos de la planilla, con la base de datos simulada.",
        "With Jest, covering sign-in, the API and payroll calculations, with a mocked database.",
    ),
    codigo: Some("https://github.com/chacolla2001-art/novatech-rrhh/blob/main/PRUEBAS.md"),
    extra: None,
    plan: &[
        (T("Alcance", "Scope"), T("Acceso por rol, empleados, planilla, permisos, gastos y asistencia.", "Role-based access, employees, payroll, leave, expenses and attendance.")),
        (T("Fuera de alcance", "Out of scope"), T("Pagos reales, declaraciones a entidades públicas y pruebas de carga.", "Real payments, filings with public agencies and load testing.")),
        (T("Enfoque", "Approach"), T("Recorrido manual por rol, casos límite en los formularios y pruebas automáticas de la API.", "Manual walkthrough per role, edge cases in forms and automated API tests.")),
        (T("Entornos", "Environments"), T("Chrome, con la aplicación en local y los datos de ejemplo.", "Chrome, with the app running locally on sample data.")),
        (T("Riesgos", "Risks"), T("Pagar mal un sueldo, que alguien vea datos que no le tocan y perder el historial.", "Paying a wrong salary, someone seeing data they should not and losing history.")),
        (T("Criterio de salida", "Exit criteria"), T("Se puede generar y aprobar la planilla del mes, y no quedan errores críticos ni altos.", "The monthly payroll can be generated and approved, with no critical or high bugs left.")),
    ],
    casos: &[
        Caso { accion: T("Entrar con la cuenta demo de administrador", "Sign in with the administrator demo account"), esperado: T("abre el panel.", "the dashboard opens."), estado: Estado::Manual },
        Caso { accion: T("Entrar con la cuenta de RRHH que muestra el acceso", "Sign in with the HR account shown on the login screen"), esperado: T("abre el panel.", "the dashboard opens."), estado: Estado::Falla("PA-04") },
        Caso { accion: T("Escribir mal la contraseña", "Type a wrong password"), esperado: T("no entra.", "access is denied."), estado: Estado::Auto },
        Caso { accion: T("Entrar con un usuario desactivado", "Sign in as a deactivated user"), esperado: T("no entra, aunque la contraseña sea correcta.", "access is denied even with the right password."), estado: Estado::Auto },
        Caso { accion: T("Generar la planilla desde la API", "Generate payroll through the API"), esperado: T("una boleta por cada empleado activo.", "one payslip per active employee."), estado: Estado::Auto },
        Caso { accion: T("Revisar una boleta", "Check a payslip"), esperado: T("el detalle cuadra con el total de descuentos.", "the line items add up to the total deductions."), estado: Estado::Auto },
        Caso { accion: T("Salario bajo", "Low salary"), esperado: T("no se cobra RC-IVA.", "no income tax (RC-IVA) is charged."), estado: Estado::Auto },
        Caso { accion: T("Pulsar «Generar Planilla»", "Click “Generar Planilla” (generate payroll)"), esperado: T("aparece la planilla del mes.", "the month's payroll appears."), estado: Estado::Falla("PA-02") },
        Caso { accion: T("Revisar los descuentos del trabajador", "Check the employee's deductions"), esperado: T("solo los que le corresponden por ley.", "only the ones the law charges to the employee."), estado: Estado::Falla("PA-01") },
        Caso { accion: T("Registrar dos veces la asistencia del día", "Record attendance twice on the same day"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Auto },
        Caso { accion: T("Buscar un empleado en minúsculas", "Search for an employee in lower case"), esperado: T("lo encuentra.", "the employee is found."), estado: Estado::Auto },
        Caso { accion: T("Dar de baja a un empleado", "Deactivate an employee"), esperado: T("su historial se conserva.", "their history is kept."), estado: Estado::Auto },
        Caso { accion: T("Aprobar un gasto", "Approve an expense"), esperado: T("cambia el estado, nunca el monto.", "the status changes, never the amount."), estado: Estado::Auto },
        Caso { accion: T("Editar los datos de un empleado", "Edit an employee's data"), esperado: T("se guardan.", "they are saved."), estado: Estado::Falla("PA-05") },
        Caso { accion: T("Registrar un salario negativo", "Enter a negative salary"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Falla("PA-08") },
    ],
    fallos: &[
        Fallo {
            id: "PA-01",
            grave: Grave::Critico,
            titulo: T("La planilla descuenta al trabajador el 10 % de salud", "Payroll deducts the 10% health contribution from the employee"),
            pasos: &[
                T("Entrar como administrador y abrir «Planilla».", "Sign in as administrator and open “Planilla” (payroll)."),
                T("Elegir marzo de 2025 y pulsar «Consultar».", "Choose March 2025 and click “Consultar” (search)."),
                T("Revisar la columna «Seg. Salud» y el líquido pagable.", "Check the “Seg. Salud” (health) column and the net pay."),
            ],
            esperado: T("el aporte de salud (10 %) lo paga el empleador; al trabajador se le descuentan pensiones (12,71 %) y, si corresponde, RC-IVA.", "in Bolivia the employer pays the 10% health contribution; the employee is charged pensions (12.71%) and, when applicable, RC-IVA."),
            obtenido: T("se resta un 10 % más del sueldo de cada persona.", "an extra 10% is taken from each person's salary."),
            sugerencia: T("registrar salud como costo del empleador y no restarlo del líquido.", "record health as an employer cost and do not subtract it from net pay."),
        },
        Fallo {
            id: "PA-02",
            grave: Grave::Critico,
            titulo: T("Generar, aprobar y exportar la planilla no hacen nada", "Generate, approve and export payroll do nothing"),
            pasos: &[
                T("Entrar como administrador y abrir «Planilla».", "Sign in as administrator and open “Planilla” (payroll)."),
                T("Pulsar «Generar Planilla», «Aprobar Todo» y «Exportar PDF».", "Click “Generar Planilla”, “Aprobar Todo” (approve all) and “Exportar PDF”."),
            ],
            esperado: T("se genera, se aprueba y se descarga la planilla.", "payroll is generated, approved and downloaded."),
            obtenido: T("ningún botón responde y no sale ninguna solicitud al servidor.", "no button responds and no request reaches the server."),
            sugerencia: T("conectar los botones con la API de planilla, que ya genera las boletas.", "connect the buttons to the payroll API, which already creates the payslips."),
        },
        Fallo {
            id: "PA-03",
            grave: Grave::Critico,
            titulo: T("Un gerente puede ver el sueldo de todos", "A manager account can see every salary"),
            pasos: &[
                T("Entrar con la cuenta demo de gerente.", "Sign in with the manager demo account."),
                T("Abrir «Planilla» en el menú.", "Open “Planilla” (payroll) in the menu."),
                T("Elegir marzo de 2025 y pulsar «Consultar».", "Choose March 2025 and click “Consultar” (search)."),
            ],
            esperado: T("los sueldos solo los ven Recursos Humanos y administración.", "only HR and administrators see salaries."),
            obtenido: T("se muestra la planilla completa, con el pago de cada persona.", "the whole payroll is shown, with each person's pay."),
            sugerencia: T("ocultar la opción para ese rol y bloquear también la página.", "hide the option for that role and block the page too."),
        },
        Fallo {
            id: "PA-04",
            grave: Grave::Alto,
            titulo: T("Dos de las tres cuentas demo del acceso no entran", "Two of the three demo accounts on the login screen do not work"),
            pasos: &[
                T("Abrir la pantalla de acceso.", "Open the login screen."),
                T("Entrar con la cuenta de RRHH que ahí se muestra.", "Sign in with the HR account listed there."),
                T("Repetir con la cuenta de Empleado.", "Repeat with the employee account."),
            ],
            esperado: T("las dos entran.", "both sign in."),
            obtenido: T("el servidor responde 401 y no se pasa del acceso.", "the server answers 401 and the login screen stays."),
            sugerencia: T("igualar las contraseñas de los datos de ejemplo con las que se muestran.", "make the seed passwords match the ones on screen."),
        },
        Fallo {
            id: "PA-05",
            grave: Grave::Alto,
            titulo: T("«Editar empleado» abre una página que no existe", "“Edit employee” opens a page that does not exist"),
            pasos: &[
                T("Entrar como administrador.", "Sign in as administrator."),
                T("Abrir «Empleados».", "Open “Empleados” (employees)."),
                T("Pulsar el lápiz de cualquier empleado.", "Click the pencil icon on any employee."),
            ],
            esperado: T("un formulario para corregir sus datos.", "a form to correct the employee's data."),
            obtenido: T("error 404; no se puede corregir ningún registro.", "a 404 error; no record can be corrected."),
            sugerencia: T("crear la pantalla de edición o quitar el ícono hasta que exista.", "build the edit screen, or remove the icon until it exists."),
        },
        Fallo {
            id: "PA-06",
            grave: Grave::Alto,
            titulo: T("No se pueden crear ni aprobar permisos ni gastos", "Leave and expense requests cannot be created or approved"),
            pasos: &[
                T("Entrar como administrador y abrir «Permisos».", "Sign in as administrator and open “Permisos” (leave)."),
                T("Pulsar «Nueva Solicitud» y luego aprobar o rechazar una pendiente.", "Click “Nueva Solicitud” (new request), then approve or reject a pending one."),
                T("Repetir en «Gastos».", "Repeat in “Gastos” (expenses)."),
            ],
            esperado: T("se abre el formulario y la solicitud cambia de estado.", "the form opens and the request changes status."),
            obtenido: T("los botones no responden.", "the buttons do not respond."),
            sugerencia: T("conectarlos con la API, que ya permite crear y cambiar el estado.", "connect them to the API, which already creates requests and changes their status."),
        },
        Fallo {
            id: "PA-07",
            grave: Grave::Medio,
            titulo: T("El filtro de la planilla no ofrece el año 2027", "The payroll filter does not offer 2027"),
            pasos: &[
                T("Abrir «Planilla» en enero de 2027, o agregar ?month=1&year=2027 a la dirección.", "Open payroll in January 2027, or add ?month=1&year=2027 to the URL."),
                T("Mirar la lista «Año».", "Look at the “Año” (year) list."),
            ],
            esperado: T("2027 aparece y queda elegido.", "2027 is listed and selected."),
            obtenido: T("la lista termina en 2026 y muestra 2023, aunque el periodo dice 1/2027.", "the list ends at 2026 and shows 2023, while the period reads 1/2027."),
            sugerencia: T("armar la lista a partir del año actual.", "build the list from the current year."),
        },
        Fallo {
            id: "PA-08",
            grave: Grave::Medio,
            titulo: T("Se acepta un salario negativo", "A negative salary is accepted"),
            pasos: &[
                T("Abrir «Empleados» y «Nuevo Empleado».", "Open employees, then “Nuevo Empleado” (new employee)."),
                T("Escribir -5000 en «Salario».", "Type -5000 in “Salario” (salary)."),
            ],
            esperado: T("el formulario y la API lo rechazan.", "both the form and the API reject it."),
            obtenido: T("el formulario lo da por válido y la API lo guarda tal cual (comprobado con la base simulada).", "the form treats it as valid and the API stores it as is (checked with a mocked database)."),
            sugerencia: T("exigir un valor mayor que cero en los dos lados.", "require a value above zero on both sides."),
        },
        Fallo {
            id: "PA-09",
            grave: Grave::Medio,
            titulo: T("Los botones de alta y exportación de ocho módulos no responden", "Create and export buttons do not respond in eight modules"),
            pasos: &[
                T("Entrar como administrador.", "Sign in as administrator."),
                T("Abrir Contratos, Departamentos, Desempeño, Reclutamiento, Documentos, Reportes, Activos o Asistencia.", "Open contracts, departments, performance, recruiting, documents, reports, assets or attendance."),
                T("Pulsar «Nuevo…», «Editar» o «Exportar».", "Click “New…”, “Edit” or “Export”."),
            ],
            esperado: T("se abre un formulario o se descarga un archivo.", "a form opens or a file downloads."),
            obtenido: T("no pasa nada.", "nothing happens."),
            sugerencia: T("ocultar los botones hasta que estén programados.", "hide the buttons until they are built."),
        },
        Fallo {
            id: "PA-10",
            grave: Grave::Bajo,
            titulo: T("La campana muestra «3» y no hace nada", "The notification bell shows “3” and does nothing"),
            pasos: &[
                T("Entrar con cualquier cuenta que funcione.", "Sign in with any working account."),
                T("Mirar la campana de arriba a la derecha.", "Look at the bell at the top right."),
                T("Hacer clic en ella.", "Click it."),
            ],
            esperado: T("una lista con tres avisos.", "a list with three notifications."),
            obtenido: T("no pasa nada y el «3» se queda.", "nothing happens and the “3” stays."),
            sugerencia: T("quitar el número hasta que existan los avisos.", "remove the number until notifications exist."),
        },
    ],
};

// ---------- SurtiBolivia ----------

const SURTI: Qa = Qa {
    slug: "smb-commerce-platform",
    csv: "surtibolivia-bugs-jira.csv",
    automaticas: 90,
    sobre: T(
        "Con Jest, sobre la API, el acceso y las reglas de precios y cupones, con la base de datos y Stripe simulados.",
        "With Jest, covering the API, access and pricing and coupon rules, with a mocked database and Stripe.",
    ),
    codigo: Some("https://github.com/chacolla2001-art/smb-commerce-platform/blob/master/PRUEBAS.md"),
    extra: Some((T("Colección de Postman: 6 solicitudes con 14 comprobaciones", "Postman collection: 6 requests with 14 checks"), "/qa/surtibolivia.postman_collection.json")),
    plan: &[
        (T("Alcance", "Scope"), T("Catálogo, búsqueda, carrito, cupones, pago y panel de administración.", "Catalog, search, cart, coupons, payment and admin panel.")),
        (T("Fuera de alcance", "Out of scope"), T("Cobros reales y pruebas de carga.", "Real charges and load testing.")),
        (T("Enfoque", "Approach"), T("Recorrido como cliente en la demo, casos límite y pruebas automáticas de la API.", "Customer walkthrough on the demo, edge cases and automated API tests.")),
        (T("Entornos", "Environments"), T("La demo publicada, en Chrome.", "The published demo, in Chrome.")),
        (T("Riesgos", "Risks"), T("Calcular mal el total, vender sin stock y no poder completar la compra.", "Wrong totals, selling out-of-stock items and not being able to complete a purchase.")),
        (T("Criterio de salida", "Exit criteria"), T("La compra completa funciona y no quedan errores críticos ni altos.", "A full purchase works, with no critical or high bugs left.")),
    ],
    casos: &[
        Caso { accion: T("Abrir las páginas públicas", "Open the public pages"), esperado: T("cargan sin error.", "they load without errors."), estado: Estado::Manual },
        Caso { accion: T("Buscar un producto por nombre", "Search for a product by name"), esperado: T("solo aparecen coincidencias.", "only matches are listed."), estado: Estado::Auto },
        Caso { accion: T("Filtrar por rango de precio", "Filter by price range"), esperado: T("solo productos del rango.", "only products in range."), estado: Estado::Auto },
        Caso { accion: T("Agregar un producto desde el catálogo", "Add a product from the catalog"), esperado: T("aparece en el carrito.", "it appears in the cart."), estado: Estado::Falla("SB-01") },
        Caso { accion: T("Subir la cantidad por encima del stock", "Raise the quantity above stock"), esperado: T("no lo permite.", "it is not allowed."), estado: Estado::Falla("SB-04") },
        Caso { accion: T("Aplicar un cupón que no existe", "Apply a coupon that does not exist"), esperado: T("aviso, y el total no cambia.", "a warning, and the total does not change."), estado: Estado::Falla("SB-02") },
        Caso { accion: T("Aplicar un cupón vencido", "Apply an expired coupon"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Auto },
        Caso { accion: T("Aplicar un cupón sin usos disponibles", "Apply a coupon with no uses left"), esperado: T("se rechaza.", "it is rejected."), estado: Estado::Auto },
        Caso { accion: T("Crear el cobro", "Create the charge"), esperado: T("el precio sale de la base, no del navegador.", "the price comes from the database, not the browser."), estado: Estado::Auto },
        Caso { accion: T("Llega la confirmación de pago (simulada)", "Payment confirmation arrives (simulated)"), esperado: T("se crea el pedido y se descuenta el stock.", "the order is created and stock goes down."), estado: Estado::Auto },
        Caso { accion: T("Pulsar «Pagar»", "Click “Pagar” (pay)"), esperado: T("abre el pago.", "checkout opens."), estado: Estado::Falla("SB-03") },
        Caso { accion: T("Un cliente intenta entrar al panel de administración", "A customer tries to open the admin panel"), esperado: T("lo devuelve fuera.", "they are redirected away."), estado: Estado::Auto },
        Caso { accion: T("Eliminar un producto", "Delete a product"), esperado: T("se desactiva y se conserva el historial.", "it is deactivated and history is kept."), estado: Estado::Auto },
    ],
    fallos: &[
        Fallo {
            id: "SB-01",
            grave: Grave::Critico,
            titulo: T("No hay botón para agregar al carrito", "There is no add-to-cart button"),
            pasos: &[
                T("Abrir la tienda.", "Open the store."),
                T("Mirar las tarjetas de productos y entrar a la página de uno.", "Look at the product cards and open a product page."),
            ],
            esperado: T("un botón «Agregar al carrito».", "an “Add to cart” button."),
            obtenido: T("no existe, así que desde el catálogo no se puede comprar.", "there is none, so nothing can be bought from the catalog."),
            sugerencia: T("usar el botón, que ya está programado, en las tarjetas y en la página del producto.", "use the already written button on the cards and on the product page."),
        },
        Fallo {
            id: "SB-02",
            grave: Grave::Critico,
            titulo: T("Un cupón inexistente se da por aplicado y el total queda en «BsNaN»", "A nonexistent coupon is reported as applied and the total becomes “BsNaN”"),
            pasos: &[
                T("Con un producto en el carrito, escribir NOEXISTE en el cupón.", "With a product in the cart, type NOEXISTE as the coupon."),
                T("Aplicar.", "Apply it."),
            ],
            esperado: T("aviso de cupón inválido y el mismo total.", "an invalid coupon warning and the same total."),
            obtenido: T("«Cupón aplicado: -BsNaN» y el total muestra «BsNaN».", "“Cupón aplicado: -BsNaN” (coupon applied) and the total shows “BsNaN”."),
            sugerencia: T("revisar si la respuesta dice que el cupón es válido antes de descontar.", "check that the response says the coupon is valid before discounting."),
        },
        Fallo {
            id: "SB-03",
            grave: Grave::Alto,
            titulo: T("«Pagar» no lleva al pago", "“Pay” does not lead to checkout"),
            pasos: &[
                T("Con un producto en el carrito, pulsar «Pagar».", "With a product in the cart, click “Pagar” (pay)."),
            ],
            esperado: T("se abre el pago en modo de prueba.", "test-mode checkout opens."),
            obtenido: T("solo aparece «Pasarela de pago en desarrollo».", "only a “payment gateway under development” message appears."),
            sugerencia: T("conectar el botón con la API de cobro, que ya está programada.", "connect the button to the checkout API, which is already written."),
        },
        Fallo {
            id: "SB-04",
            grave: Grave::Alto,
            titulo: T("El carrito deja pedir más unidades de las que hay", "The cart allows more units than are in stock"),
            pasos: &[
                T("Poner en el carrito la «Hamaca Artesanal» (10 en stock).", "Put the “Hamaca Artesanal” hammock (10 in stock) in the cart."),
                T("Pulsar + hasta 11.", "Press + until it reads 11."),
            ],
            esperado: T("la cantidad se detiene en 10 con un aviso.", "the quantity stops at 10 with a warning."),
            obtenido: T("sube a 11 y cobra las 11.", "it goes to 11 and prices all 11."),
            sugerencia: T("limitar la cantidad al stock, y volver a revisarlo al cobrar.", "cap the quantity at stock and check it again at checkout."),
        },
        Fallo {
            id: "SB-05",
            grave: Grave::Medio,
            titulo: T("Los cupones de ejemplo están vencidos", "The sample coupons are expired"),
            pasos: &[
                T("Con un producto en el carrito, aplicar SURTI10.", "With a product in the cart, apply SURTI10."),
            ],
            esperado: T("un cupón de la demo que funcione.", "a demo coupon that works."),
            obtenido: T("la respuesta es «Cupón expirado».", "the answer is “Cupón expirado” (coupon expired)."),
            sugerencia: T("dar a los cupones de ejemplo una fecha de vigencia larga.", "give the sample coupons a long validity date."),
        },
        Fallo {
            id: "SB-06",
            grave: Grave::Bajo,
            titulo: T("El cupón escrito en minúsculas no se reconoce", "A coupon typed in lower case is not recognised"),
            pasos: &[
                T("Aplicar «surti10» en lugar de «SURTI10».", "Apply “surti10” instead of “SURTI10”."),
            ],
            esperado: T("la misma respuesta que en mayúsculas.", "the same answer as in upper case."),
            obtenido: T("«Cupón inválido o inactivo».", "“Cupón inválido o inactivo” (invalid or inactive coupon)."),
            sugerencia: T("pasar el código a mayúsculas antes de buscarlo.", "upper-case the code before looking it up."),
        },
        Fallo {
            id: "SB-07",
            grave: Grave::Bajo,
            titulo: T("La foto de la hamaca muestra un comedor", "The hammock photo shows a dining room"),
            pasos: &[
                T("Buscar «Hamaca Artesanal» y mirar su foto.", "Find “Hamaca Artesanal” and look at its photo."),
            ],
            esperado: T("la foto de una hamaca.", "a photo of a hammock."),
            obtenido: T("una mesa con sillas.", "a table with chairs."),
            sugerencia: T("cambiar la imagen.", "replace the image."),
        },
    ],
};

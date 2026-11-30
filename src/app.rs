//! Root component: login/captcha flow, tab bar and screen routing.

use dioxus::prelude::*;
use sastrakit::{
    CaptchaChallenge, Credentials, CurriculumProgram, FacultyMember, PortalData, PublicData,
    SyncService,
};

use crate::campus;
use crate::captcha::solve_captcha;
use crate::components::TabButton;
use crate::views::{
    portal::{
        AbsentHoursView, AttendanceView, CoursesView, ExamsView, GradesView, HostelView, MarksView,
        ProfileView,
    },
    public::{
        CalendarView, CurriculumView, FacultyDetailView, FacultyView, ProgramDetailView,
        UpdatesView,
    },
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    // Portal (authenticated)
    Profile,
    Attendance,
    Marks,
    Grades,
    Exams,
    Hostel,
    Absent,
    Courses,
    // Public website (no login required)
    Updates,
    Curriculum,
    Faculty,
    Calendar,
    Map,
}

#[component]
pub fn App() -> Element {
    let sync_service = use_hook(SyncService::default);

    // Authentication state
    let mut reg_no = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut captcha_input = use_signal(String::new);
    let mut captcha_challenge = use_signal(|| None::<CaptchaChallenge>);
    let mut is_logged_in = use_signal(|| false);

    // Navigation: public pages are available before and after login.
    let mut active_tab = use_signal(|| Tab::Updates);

    // Application state
    let mut status_msg = use_signal(|| "Initializing application...".to_string());
    let mut ocr_debug = use_signal(String::new);
    let mut is_loading = use_signal(|| false);
    let mut portal_data = use_signal(PortalData::default);
    let mut public_data = use_signal(PublicData::default);
    let mut public_loading = use_signal(|| false);
    let mut public_status = use_signal(|| "Loading public data...".to_string());

    // Drill-down state
    let mut selected_faculty: Signal<Option<FacultyMember>> = use_signal(|| None);

    let mut selected_program: Signal<Option<CurriculumProgram>> = use_signal(|| None);

    // ---------------------------------------------------------
    // INITIAL PUBLIC DATA LOAD
    // ---------------------------------------------------------

    let svc_for_public = sync_service.clone();

    use_effect(move || {
        let svc = svc_for_public.clone();

        spawn(async move {
            public_loading.set(true);
            public_status.set("Loading public information...".to_string());

            match svc.refresh_public().await {
                Ok(()) => {
                    public_data.set(svc.get_public_data());
                    public_status.set("Public information loaded.".to_string());
                }
                Err(err) => {
                    public_status.set(format!("Failed to load public information: {err}"));
                }
            }

            public_loading.set(false);
        });
    });

    // ---------------------------------------------------------
    // INITIAL CAPTCHA LOAD
    // ---------------------------------------------------------

    let service_for_load = sync_service.clone();

    use_effect(move || {
        let svc = service_for_load.clone();

        spawn(async move {
            is_loading.set(true);
            status_msg.set("Loading captcha...".to_string());

            match svc.fetch_captcha().await {
                Ok(ch) => {
                    let (ocr_text, ocr_info) = solve_captcha(&svc, &ch.data_uri);
                    ocr_debug.set(ocr_info);
                    if let Some(ocr_text) = ocr_text {
                        captcha_input.set(ocr_text);
                        status_msg.set(
                            "Captcha automatically recognized. Verify before signing in."
                                .to_string(),
                        );
                    } else {
                        status_msg.set("Enter the captcha shown below.".to_string());
                    }

                    captcha_challenge.set(Some(ch));
                }

                Err(err) => {
                    status_msg.set(format!("Failed to load captcha: {err}"));
                }
            }

            is_loading.set(false);
        });
    });

    // ---------------------------------------------------------
    // RELOAD CAPTCHA
    // ---------------------------------------------------------

    let reload_captcha = {
        let svc = sync_service.clone();

        move |_| {
            if is_loading() {
                return;
            }

            let svc = svc.clone();

            spawn(async move {
                is_loading.set(true);
                status_msg.set("Refreshing captcha...".to_string());

                captcha_input.set(String::new());
                captcha_challenge.set(None);

                match svc.fetch_captcha().await {
                    Ok(ch) => {
                        let (ocr_text, ocr_info) = solve_captcha(&svc, &ch.data_uri);
                        ocr_debug.set(ocr_info);
                        if let Some(ocr_text) = ocr_text {
                            captcha_input.set(ocr_text);
                            status_msg.set("Captcha automatically recognized.".to_string());
                        } else {
                            status_msg.set("Enter the new captcha.".to_string());
                        }

                        captcha_challenge.set(Some(ch));
                    }

                    Err(err) => {
                        status_msg.set(format!("Captcha refresh failed: {err}"));
                    }
                }

                is_loading.set(false);
            });
        }
    };

    // ---------------------------------------------------------
    // LOGIN
    // ---------------------------------------------------------

    let on_login = {
        let svc = sync_service.clone();

        move |_| {
            if is_loading() {
                return;
            }

            let svc = svc.clone();

            let reg = reg_no().trim().to_string();
            let pwd = password();
            let cap = captcha_input().trim().to_string();
            let challenge = captcha_challenge();

            if reg.is_empty() || pwd.is_empty() || cap.is_empty() {
                status_msg.set("Please fill in all login fields.".to_string());
                return;
            }

            let Some(challenge) = challenge else {
                status_msg.set("Captcha is unavailable. Please reload it.".to_string());
                return;
            };

            spawn(async move {
                is_loading.set(true);
                status_msg.set("Authenticating and synchronizing student data...".to_string());

                let creds = Credentials {
                    reg_number: reg,
                    password: pwd,
                };

                match svc
                    .login_and_sync(&creds, &cap, &challenge.session_id)
                    .await
                {
                    Ok(()) => {
                        // Read the synchronized private data.
                        portal_data.set(svc.storage().get_portal_data());

                        // Change authentication state.
                        is_logged_in.set(true);

                        // Open the private dashboard.
                        active_tab.set(Tab::Profile);

                        // Clear login form state.
                        password.set(String::new());
                        captcha_input.set(String::new());
                        captcha_challenge.set(None);

                        status_msg.set("Login successful! Welcome to your dashboard.".to_string());
                    }

                    Err(err) => {
                        status_msg.set(format!("Login failed: {err}"));

                        // Get a fresh captcha after unsuccessful login.
                        captcha_input.set(String::new());
                        captcha_challenge.set(None);

                        match svc.fetch_captcha().await {
                            Ok(new_ch) => {
                                captcha_challenge.set(Some(new_ch));
                            }
                            Err(captcha_err) => {
                                status_msg.set(format!(
                                    "Login failed: {err}. Captcha refresh failed: {captcha_err}"
                                ));
                            }
                        }
                    }
                }

                is_loading.set(false);
            });
        }
    };

    // ---------------------------------------------------------
    // LOGOUT
    // ---------------------------------------------------------

    let on_logout = {
        let svc = sync_service.clone();

        move |_| {
            // Clear the stored authentication session.
            svc.storage().clear_session();

            // Clear private application state.
            is_logged_in.set(false);
            portal_data.set(PortalData::default());

            // Reset navigation.
            active_tab.set(Tab::Updates);

            // Reset private UI state.
            password.set(String::new());
            reg_no.set(String::new());
            captcha_input.set(String::new());
            captcha_challenge.set(None);

            selected_faculty.set(None);
            selected_program.set(None);

            status_msg.set("You have successfully logged out.".to_string());

            // Reload captcha for the login screen.
            let svc = svc.clone();

            spawn(async move {
                is_loading.set(true);

                match svc.fetch_captcha().await {
                    Ok(ch) => {
                        captcha_challenge.set(Some(ch));
                    }

                    Err(err) => {
                        status_msg.set(format!("Logged out, but captcha loading failed: {err}"));
                    }
                }

                is_loading.set(false);
            });
        }
    };

    // ---------------------------------------------------------
    // REFRESH PUBLIC DATA
    // ---------------------------------------------------------

    let refresh_public = {
        let svc = sync_service.clone();

        move |_| {
            if public_loading() {
                return;
            }

            let svc = svc.clone();

            spawn(async move {
                public_loading.set(true);
                public_status.set("Refreshing public information...".to_string());

                match svc.refresh_public().await {
                    Ok(()) => {
                        public_data.set(svc.get_public_data());

                        // Reset drill-down pages to avoid stale details.
                        selected_program.set(None);
                        selected_faculty.set(None);

                        public_status.set("Public information refreshed successfully.".to_string());
                    }

                    Err(err) => {
                        public_status.set(format!("Public refresh failed: {err}"));
                    }
                }

                public_loading.set(false);
            });
        }
    };

    // ---------------------------------------------------------
    // APPLICATION UI
    // ---------------------------------------------------------

    rsx! {
        div {
            style: "
                font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
                background: #f1f5f9;
                min-height: 100vh;
                padding: 12px;
                color: #1e293b;
                box-sizing: border-box;
            ",

            // =================================================
            // HEADER
            // =================================================

            div {
                style: "
                    background: #172f68;
                    color: white;
                    padding: 16px 20px;
                    border-radius: 10px;
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                    flex-wrap: wrap;
                    gap: 12px;
                    margin-bottom: 14px;
                ",

                div {
                    h1 {
                        style: "
                            font-size: 1.35rem;
                            margin: 0;
                            font-weight: 750;
                        ",
                        "NUTS"
                    }

                    p {
                        style: "
                            font-size: 0.78rem;
                            color: #bfdbfe;
                            margin: 4px 0 0 0;
                        ",
                        "SASTRA Student Portal"
                    }
                }

                div {
                    style: "
                        display: flex;
                        align-items: center;
                        gap: 10px;
                    ",

                    if public_loading() {
                        span {
                            style: "font-size: 0.8rem; color: #bfdbfe;",
                            "↻ Syncing..."
                        }
                    }

                    if is_logged_in() {
                        div {
                            style: "
                                background: #1e40af;
                                padding: 6px 10px;
                                border-radius: 6px;
                                font-size: 0.8rem;
                            ",
                            "Student"
                        }

                        button {
                            style: "
                                background: #dc2626;
                                color: white;
                                border: none;
                                padding: 8px 14px;
                                border-radius: 6px;
                                font-weight: 600;
                                cursor: pointer;
                            ",
                            onclick: on_logout,
                            "Logout"
                        }
                    }
                }
            }

            // =================================================
            // STATUS BAR
            // =================================================

            div {
                style: "
                    background: white;
                    border: 1px solid #e2e8f0;
                    padding: 9px 13px;
                    border-radius: 7px;
                    font-size: 0.82rem;
                    margin-bottom: 14px;
                    color: #475569;
                ",

                "{status_msg()}"
            }

            // =================================================
            // PUBLIC NAVIGATION
            // ALWAYS VISIBLE
            // =================================================

            div {
                style: "
                    background: white;
                    padding: 12px;
                    border-radius: 9px;
                    margin-bottom: 12px;
                    border: 1px solid #e2e8f0;
                ",

                div {
                    style: "
                        display: flex;
                        align-items: center;
                        justify-content: space-between;
                        flex-wrap: wrap;
                        gap: 8px;
                        margin-bottom: 10px;
                    ",

                    div {
                        style: "
                            font-size: 0.78rem;
                            font-weight: 700;
                            color: #64748b;
                            text-transform: uppercase;
                            letter-spacing: 0.06em;
                        ",
                        "Public Information"
                    }

                    button {
                        style: "
                            background: #eff6ff;
                            color: #1d4ed8;
                            border: 1px solid #bfdbfe;
                            padding: 6px 11px;
                            border-radius: 6px;
                            font-size: 0.78rem;
                            cursor: pointer;
                        ",
                        disabled: public_loading(),
                        onclick: refresh_public,

                        if public_loading() {
                            "Refreshing..."
                        } else {
                            "↻ Refresh"
                        }
                    }
                }

                div {
                    style: "
                        display: flex;
                        flex-wrap: wrap;
                        gap: 7px;
                    ",

                    TabButton {
                        title: "📢 Updates",
                        active: active_tab() == Tab::Updates,
                        onclick: move |_| {
                            active_tab.set(Tab::Updates);
                        }
                    }

                    TabButton {
                        title: "📚 Curriculum",
                        active: active_tab() == Tab::Curriculum,
                        onclick: move |_| {
                            active_tab.set(Tab::Curriculum);
                            selected_program.set(None);
                        }
                    }

                    TabButton {
                        title: "👨‍🏫 Faculty",
                        active: active_tab() == Tab::Faculty,
                        onclick: move |_| {
                            active_tab.set(Tab::Faculty);
                            selected_faculty.set(None);
                        }
                    }

                    TabButton {
                        title: "📅 Calendar",
                        active: active_tab() == Tab::Calendar,
                        onclick: move |_| {
                            active_tab.set(Tab::Calendar);
                        }
                    }

                    TabButton {
                        title: "🗺️ Map",
                        active: active_tab() == Tab::Map,
                        onclick: move |_| {
                            active_tab.set(Tab::Map);
                        }
                    }
                }
            }

            // =================================================
            // PRIVATE NAVIGATION
            // ONLY VISIBLE AFTER LOGIN
            // =================================================

            if is_logged_in() {
                div {
                    style: "
                        background: white;
                        padding: 12px;
                        border-radius: 9px;
                        margin-bottom: 12px;
                        border: 1px solid #e2e8f0;
                    ",

                    div {
                        style: "
                            font-size: 0.78rem;
                            font-weight: 700;
                            color: #64748b;
                            text-transform: uppercase;
                            letter-spacing: 0.06em;
                            margin-bottom: 10px;
                        ",
                        "My Student Portal"
                    }

                    div {
                        style: "
                            display: flex;
                            flex-wrap: wrap;
                            gap: 7px;
                        ",

                        TabButton {
                            title: "Profile",
                            active: active_tab() == Tab::Profile,
                            onclick: move |_| active_tab.set(Tab::Profile)
                        }

                        TabButton {
                            title: "Attendance",
                            active: active_tab() == Tab::Attendance,
                            onclick: move |_| active_tab.set(Tab::Attendance)
                        }

                        TabButton {
                            title: "Marks",
                            active: active_tab() == Tab::Marks,
                            onclick: move |_| active_tab.set(Tab::Marks)
                        }

                        TabButton {
                            title: "Grades",
                            active: active_tab() == Tab::Grades,
                            onclick: move |_| active_tab.set(Tab::Grades)
                        }

                        TabButton {
                            title: "Exams",
                            active: active_tab() == Tab::Exams,
                            onclick: move |_| active_tab.set(Tab::Exams)
                        }

                        TabButton {
                            title: "Hostel",
                            active: active_tab() == Tab::Hostel,
                            onclick: move |_| active_tab.set(Tab::Hostel)
                        }

                        TabButton {
                            title: "Absent Hours",
                            active: active_tab() == Tab::Absent,
                            onclick: move |_| active_tab.set(Tab::Absent)
                        }

                        TabButton {
                            title: "Courses",
                            active: active_tab() == Tab::Courses,
                            onclick: move |_| active_tab.set(Tab::Courses)
                        }
                    }
                }
            }

            // =================================================
            // MAIN CONTENT AREA
            // =================================================

            if !is_logged_in() {
                // Login panel and public page are displayed
                // independently in a responsive layout.

                div {
                    style: "
                        display: grid;
                        grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr));
                        gap: 14px;
                        align-items: start;
                    ",

                    // LOGIN PANEL

                    div {
                        style: "
                            background: white;
                            padding: 18px;
                            border-radius: 9px;
                            border: 1px solid #e2e8f0;
                            box-shadow: 0 1px 3px rgba(0,0,0,0.04);
                        ",

                        h2 {
                            style: "
                                font-size: 1.1rem;
                                margin: 0 0 5px 0;
                                color: #1e3a8a;
                            ",
                            "Student Login"
                        }

                        p {
                            style: "
                                font-size: 0.8rem;
                                color: #64748b;
                                margin: 0 0 18px 0;
                            ",
                            "Sign in to access your personal academic records."
                        }

                        // Register number

                        div {
                            style: "margin-bottom: 13px;",

                            label {
                                style: "
                                    display: block;
                                    font-size: 0.82rem;
                                    font-weight: 600;
                                    margin-bottom: 5px;
                                ",
                                "Register Number"
                            }

                            input {
                                style: "
                                    width: 100%;
                                    box-sizing: border-box;
                                    padding: 10px;
                                    border: 1px solid #cbd5e1;
                                    border-radius: 6px;
                                    font-size: 0.9rem;
                                ",
                                r#type: "text",
                                placeholder: "Enter register number",
                                value: "{reg_no()}",
                                disabled: is_loading(),
                                oninput: move |e| reg_no.set(e.value()),
                            }
                        }

                        // Password

                        div {
                            style: "margin-bottom: 13px;",

                            label {
                                style: "
                                    display: block;
                                    font-size: 0.82rem;
                                    font-weight: 600;
                                    margin-bottom: 5px;
                                ",
                                "Password"
                            }

                            input {
                                style: "
                                    width: 100%;
                                    box-sizing: border-box;
                                    padding: 10px;
                                    border: 1px solid #cbd5e1;
                                    border-radius: 6px;
                                    font-size: 0.9rem;
                                ",
                                r#type: "password",
                                placeholder: "Enter portal password",
                                value: "{password()}",
                                disabled: is_loading(),
                                oninput: move |e| password.set(e.value()),
                            }
                        }

                        // CAPTCHA

                        div {
                            style: "margin-bottom: 13px;",

                            label {
                                style: "
                                    display: block;
                                    font-size: 0.82rem;
                                    font-weight: 600;
                                    margin-bottom: 7px;
                                ",
                                "Captcha Verification"
                            }

                            if let Some(ch) = captcha_challenge() {
                                div {
                                    style: "
                                        display: flex;
                                        align-items: center;
                                        gap: 10px;
                                        margin-bottom: 9px;
                                        flex-wrap: wrap;
                                    ",

                                    img {
                                        src: "{ch.data_uri}",
                                        alt: "Captcha",
                                        style: "
                                            height: 48px;
                                            max-width: 180px;
                                            object-fit: contain;
                                            border: 1px solid #cbd5e1;
                                            border-radius: 5px;
                                        ",
                                    }

                                    button {
                                        style: "
                                            background: #f1f5f9;
                                            border: 1px solid #cbd5e1;
                                            padding: 8px 11px;
                                            border-radius: 6px;
                                            cursor: pointer;
                                            font-size: 0.8rem;
                                        ",
                                        disabled: is_loading(),
                                        onclick: reload_captcha,
                                        "↻ Reload"
                                    }
                                }
                            } else {
                                p {
                                    style: "
                                        font-size: 0.8rem;
                                        color: #64748b;
                                    ",
                                    "Captcha image is loading..."
                                }
                            }

                            input {
                                style: "
                                    width: 100%;
                                    box-sizing: border-box;
                                    padding: 10px;
                                    border: 1px solid #cbd5e1;
                                    border-radius: 6px;
                                    font-size: 0.9rem;
                                ",
                                r#type: "text",
                                placeholder: "Enter captcha",
                                value: "{captcha_input()}",
                                disabled: is_loading(),
                                oninput: move |e| captcha_input.set(e.value()),
                            }

                            if !ocr_debug().is_empty() {
                                div {
                                    style: "
                                        margin-top: 6px;
                                        padding: 6px 8px;
                                        background: #f8fafc;
                                        border: 1px solid #e2e8f0;
                                        border-radius: 4px;
                                        font-family: monospace;
                                        font-size: 0.75rem;
                                        color: #475569;
                                        word-break: break-word;
                                    ",
                                    "OCR: {ocr_debug()}"
                                }
                            }
                        }

                        // LOGIN BUTTON

                        button {
                            style: "
                                width: 100%;
                                background: #2563eb;
                                color: white;
                                padding: 12px;
                                border: none;
                                border-radius: 6px;
                                font-size: 0.92rem;
                                font-weight: 700;
                                cursor: pointer;
                                margin-top: 5px;
                                opacity: if is_loading() { 0.65 } else { 1.0 };
                            ",
                            disabled: is_loading() || captcha_challenge().is_none(),
                            onclick: on_login,

                            if is_loading() {
                                "Please wait..."
                            } else {
                                "Sign In"
                            }
                        }

                        p {
                            style: "
                                font-size: 0.72rem;
                                color: #94a3b8;
                                margin: 12px 0 0 0;
                                text-align: center;
                            ",
                            "Your credentials are used to authenticate with the student portal."
                        }
                    }

                    // PUBLIC CONTENT

                    div {
                        style: "
                            min-width: 0;
                            background: white;
                            padding: 16px;
                            border-radius: 9px;
                            border: 1px solid #e2e8f0;
                            box-shadow: 0 1px 3px rgba(0,0,0,0.04);
                        ",

                        match active_tab() {
                            Tab::Updates => rsx! {
                                UpdatesView {
                                    academic_updates: public_data().academic_updates,
                                    news_events: public_data().news_events,
                                    loading: public_loading(),
                                }
                            },

                            Tab::Curriculum => {
                                if let Some(prog) = selected_program() {
                                    rsx! {
                                        ProgramDetailView {
                                            program: prog,
                                            on_back: move |_| {
                                                selected_program.set(None);
                                            },
                                        }
                                    }
                                } else {
                                    rsx! {
                                        CurriculumView {
                                            list: public_data().curriculum,
                                            loading: public_loading(),
                                            on_select: move |p| {
                                                selected_program.set(Some(p));
                                            },
                                        }
                                    }
                                }
                            }

                            Tab::Faculty => {
                                if let Some(fac) = selected_faculty() {
                                    rsx! {
                                        FacultyDetailView {
                                            member: fac,
                                            on_back: move |_| {
                                                selected_faculty.set(None);
                                            },
                                        }
                                    }
                                } else {
                                    rsx! {
                                        FacultyView {
                                            list: public_data().faculty,
                                            loading: public_loading(),
                                            on_select: move |f| {
                                                selected_faculty.set(Some(f));
                                            },
                                        }
                                    }
                                }
                            }

                            Tab::Calendar => rsx! {
                                CalendarView {
                                    list: public_data().calendar,
                                    loading: public_loading(),
                                }
                            },

                            Tab::Map => rsx! { campus::CampusMap { on_close: move |()| active_tab.set(Tab::Updates) } },

                            _ => rsx! {
                                div {
                                    p {
                                        "Please sign in to access this section."
                                    }
                                }
                            },
                        }
                    }
                }
            } else {
                // AUTHENTICATED DASHBOARD

                div {
                    style: "
                        background: white;
                        padding: 18px;
                        border-radius: 9px;
                        border: 1px solid #e2e8f0;
                        box-shadow: 0 1px 3px rgba(0,0,0,0.04);
                        min-width: 0;
                    ",

                    match active_tab() {
                        // PRIVATE PAGES

                        Tab::Profile => rsx! {
                            ProfileView {
                                profile: portal_data().profile
                            }
                        },

                        Tab::Attendance => rsx! {
                            AttendanceView {
                                list: portal_data().attendance
                            }
                        },

                        Tab::Marks => rsx! {
                            MarksView {
                                list: portal_data().marks
                            }
                        },

                        Tab::Grades => rsx! {
                            GradesView {
                                gpa: portal_data().gpa,
                                list: portal_data().grades
                            }
                        },

                        Tab::Exams => rsx! {
                            ExamsView {
                                list: portal_data().exams
                            }
                        },

                        Tab::Hostel => rsx! {
                            HostelView {
                                hostel: portal_data().hostel
                            }
                        },

                        Tab::Absent => rsx! {
                            AbsentHoursView {
                                list: portal_data().absent_hours
                            }
                        },

                        Tab::Courses => rsx! {
                            CoursesView {
                                list: portal_data().course_history
                            }
                        },

                        // PUBLIC PAGES

                        Tab::Updates => rsx! {
                            UpdatesView {
                                academic_updates: public_data().academic_updates,
                                news_events: public_data().news_events,
                                loading: public_loading(),
                            }
                        },

                        Tab::Curriculum => {
                            if let Some(prog) = selected_program() {
                                rsx! {
                                    ProgramDetailView {
                                        program: prog,
                                        on_back: move |_| {
                                            selected_program.set(None);
                                        },
                                    }
                                }
                            } else {
                                rsx! {
                                    CurriculumView {
                                        list: public_data().curriculum,
                                        loading: public_loading(),
                                        on_select: move |p| {
                                            selected_program.set(Some(p));
                                        },
                                    }
                                }
                            }
                        }

                        Tab::Faculty => {
                            if let Some(fac) = selected_faculty() {
                                rsx! {
                                    FacultyDetailView {
                                        member: fac,
                                        on_back: move |_| {
                                            selected_faculty.set(None);
                                        },
                                    }
                                }
                            } else {
                                rsx! {
                                    FacultyView {
                                        list: public_data().faculty,
                                        loading: public_loading(),
                                        on_select: move |f| {
                                            selected_faculty.set(Some(f));
                                        },
                                    }
                                }
                            }
                        }

                        Tab::Calendar => rsx! {
                            CalendarView {
                                list: public_data().calendar,
                                loading: public_loading(),
                            }
                        },

                        Tab::Map => rsx! { campus::CampusMap { on_close: move |()| active_tab.set(Tab::Updates) } },
                    }
                }
            }

            // =================================================
            // PUBLIC DATA STATUS
            // =================================================

            div {
                style: "
                    font-size: 0.72rem;
                    color: #94a3b8;
                    text-align: center;
                    padding: 14px 0 4px 0;
                ",
                "{public_status()}"
            }
        }
    }
}

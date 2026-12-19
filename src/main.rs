
#![windows_subsystem = "windows"]

use std::{
    ffi::OsStr,
    fs,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::null_mut,
};

use windows::{
    core::{w, PCWSTR},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            },
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            Controls::{PBM_SETPOS, PROGRESS_CLASSW},
            Shell::{
                FileOpenDialog, IFileDialog, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
                SIGDN_FILESYSPATH,
            },
            WindowsAndMessaging::*,
        },
    },
};

const ID_ACCEPT: i32 = 1001;
const ID_DECLINE: i32 = 1002;
const ID_BROWSE: i32 = 1003;
const ID_INSTALL: i32 = 1004;
const ID_CLOSE: i32 = 1005;
const ID_LICENSE: i32 = 1006;
const ID_DESCRIPTION: i32 = 1007;
const ID_PATH: i32 = 1008;
const ID_STATUS: i32 = 1009;
const ID_PROGRESS: i32 = 1010;

#[derive(Clone, Copy)]
enum Lang {
    Fr,
    En,
    De,
    Es,
}

struct Texts {
    title: &'static str,
    license_title: &'static str,
    license_desc: &'static str,
    accept: &'static str,
    decline: &'static str,
    install_title: &'static str,
    install_desc: &'static str,
    browse: &'static str,
    install: &'static str,
    close: &'static str,
    ready: &'static str,
    installing: &'static str,
    done: &'static str,
    error: &'static str,
    license: &'static str,
}

fn texts(lang: Lang) -> Texts {
    match lang {
        Lang::Fr => Texts {
            title: "Themes-Vault Setup",
            license_title: "Contrat de licence Themes-Vault",
            license_desc: "Veuillez lire et accepter les termes de la licence avant de continuer.",
            accept: "J'accepte",
            decline: "Refuser",
            install_title: "Installation de Themes-Vault",
            install_desc: "Choisissez le dossier d'installation puis cliquez sur Installer.",
            browse: "Parcourir...",
            install: "Installer",
            close: "Fermer",
            ready: "Prêt.",
            installing: "Installation en cours...",
            done: "Installation terminée.",
            error: "Erreur : ",
            license: "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 juin 2007\n\nCopyright (C) 2026 Themes-Vault Contributors\n\nCe projet est distribué sous licence GNU General Public License version 3 (GPL-3.0).\n\nVous pouvez utiliser, étudier, copier, modifier et redistribuer ce logiciel selon les termes de la GNU GPL v3.0.\n\nToute distribution de ce logiciel ou d'œuvres dérivées doit respecter les termes de la GNU GPL v3.0, y compris l'obligation de fournir le code source correspondant.\n\nCe logiciel est fourni EN L'ÉTAT, SANS GARANTIE D'AUCUNE SORTE, EXPRESSE OU IMPLICITE.\n\nPour le texte complet de la licence, voir :\nhttps://www.gnu.org/licenses/gpl-3.0.txt",
        },
        Lang::De => Texts {
            title: "Themes-Vault Setup",
            license_title: "Themes-Vault Lizenzvertrag",
            license_desc: "Bitte lesen und akzeptieren Sie die Lizenzbedingungen, bevor Sie fortfahren.",
            accept: "Akzeptieren",
            decline: "Ablehnen",
            install_title: "Themes-Vault installieren",
            install_desc: "Wählen Sie den Installationsordner und klicken Sie auf Installieren.",
            browse: "Durchsuchen...",
            install: "Installieren",
            close: "Schließen",
            ready: "Bereit.",
            installing: "Installation läuft...",
            done: "Installation abgeschlossen.",
            error: "Fehler: ",
            license: "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29. Juni 2007\n\nCopyright (C) 2026 Themes-Vault Contributors\n\nDieses Projekt steht unter der GNU General Public License, Version 3 (GPL-3.0).\n\nSie dürfen diese Software unter den Bedingungen der GNU GPL v3.0 nutzen, studieren, kopieren, ändern und weiterverbreiten.\n\nJede Weitergabe dieser Software oder abgeleiteter Werke muss die Bedingungen der GNU GPL v3.0 einhalten, einschließlich der Pflicht, den entsprechenden Quellcode bereitzustellen.\n\nDiese Software wird WIE BESEHEN bereitgestellt, OHNE JEGLICHE GEWÄHRLEISTUNG, AUSDRÜCKLICH ODER STILLSCHWEIGEND.\n\nDen vollständigen Lizenztext finden Sie unter:\nhttps://www.gnu.org/licenses/gpl-3.0.txt",
        },
        Lang::Es => Texts {
            title: "Themes-Vault Setup",
            license_title: "Contrato de licencia de Themes-Vault",
            license_desc: "Lea y acepte los términos de la licencia antes de continuar.",
            accept: "Aceptar",
            decline: "Rechazar",
            install_title: "Instalación de Themes-Vault",
            install_desc: "Elija la carpeta de instalación y haga clic en Instalar.",
            browse: "Examinar...",
            install: "Instalar",
            close: "Cerrar",
            ready: "Listo.",
            installing: "Instalación en curso...",
            done: "Instalación completada.",
            error: "Error: ",
            license: "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 de junio de 2007\n\nCopyright (C) 2026 Themes-Vault Contributors\n\nEste proyecto está licenciado bajo la GNU General Public License, versión 3 (GPL-3.0).\n\nPuede usar, estudiar, copiar, modificar y redistribuir este software bajo los términos de la GNU GPL v3.0.\n\nCualquier distribución de este software u obras derivadas debe cumplir los términos de la GNU GPL v3.0, incluida la obligación de proporcionar el código fuente correspondiente.\n\nEste software se proporciona TAL CUAL, SIN GARANTÍA DE NINGÚN TIPO, EXPRESA O IMPLÍCITA.\n\nPara ver los términos completos de la licencia, visite:\nhttps://www.gnu.org/licenses/gpl-3.0.txt",
        },
        Lang::En => Texts {
            title: "Themes-Vault Setup",
            license_title: "Themes-Vault License Agreement",
            license_desc: "Please read and accept the license terms before continuing.",
            accept: "Accept",
            decline: "Decline",
            install_title: "Install Themes-Vault",
            install_desc: "Choose the installation folder and click Install.",
            browse: "Browse...",
            install: "Install",
            close: "Close",
            ready: "Ready.",
            installing: "Installing...",
            done: "Installation complete.",
            error: "Error: ",
            license: "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2026 Themes-Vault Contributors\n\nEveryone is permitted to copy and distribute verbatim copies of this license document, but changing it is not allowed.\n\nThis project is licensed under the GNU General Public License, version 3 (GPL-3.0).\n\nYou may use, study, copy, modify, and redistribute this software under the terms of the GNU GPL v3.0.\n\nAny distribution of this software or derivative works must comply with the terms of the GNU GPL v3.0, including the requirement to provide corresponding source code.\n\nThis software is provided AS IS, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED.\n\nFor the complete license terms, see:\nhttps://www.gnu.org/licenses/gpl-3.0.txt",
        },
    }
}

fn wide(value: &str) -> Vec<u16> {
    OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

fn detect_lang() -> Lang {
    let lang = std::env::var("TV_LANG")
        .ok()
        .or_else(|| std::env::var("LANG").ok())
        .unwrap_or_default()
        .to_lowercase();

    if lang.starts_with("fr") {
        Lang::Fr
    } else if lang.starts_with("de") {
        Lang::De
    } else if lang.starts_with("es") {
        Lang::Es
    } else {
        Lang::En
    }
}

struct App {
    stage: u8,
    install_path: PathBuf,
    texts: Texts,
    hwnd: HWND,
}

fn get_control(parent: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(parent, id).unwrap_or_default() }
}

fn control(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    id: i32,
    style: WINDOW_STYLE,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> HWND {
    let label = wide(text);

    unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(label.as_ptr()),
            style | WS_CHILD | WS_VISIBLE,
            x,
            y,
            width,
            height,
            Some(parent),
            Some(HMENU(id as usize as *mut _)),
            None,
            None,
        )
        .unwrap_or_default()
    }
}

fn set_text(hwnd: HWND, value: &str) {
    let value = wide(value);

    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(value.as_ptr()));
    }
}

fn show_stage(app: &App) {
    unsafe {
        let ids = [
            ID_LICENSE,
            ID_ACCEPT,
            ID_DECLINE,
            ID_PATH,
            ID_BROWSE,
            ID_INSTALL,
            ID_CLOSE,
            ID_PROGRESS,
            ID_STATUS,
        ];

        for id in ids {
            let hwnd = get_control(app.hwnd, id);

            if !hwnd.0.is_null() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }

        let title = get_control(app.hwnd, 2000);
        let description = get_control(app.hwnd, ID_DESCRIPTION);

        if app.stage == 0 {
            set_text(title, app.texts.license_title);
            set_text(description, app.texts.license_desc);

            for id in [ID_LICENSE, ID_ACCEPT, ID_DECLINE] {
                let _ = ShowWindow(get_control(app.hwnd, id), SW_SHOW);
            }
        } else {
            set_text(title, app.texts.install_title);
            set_text(description, app.texts.install_desc);

            for id in [
                ID_PATH,
                ID_BROWSE,
                ID_INSTALL,
                ID_CLOSE,
                ID_PROGRESS,
                ID_STATUS,
            ] {
                let _ = ShowWindow(get_control(app.hwnd, id), SW_SHOW);
            }

            set_text(
                get_control(app.hwnd, ID_PATH),
                &app.install_path.to_string_lossy(),
            );

            set_text(get_control(app.hwnd, ID_STATUS), app.texts.ready);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let create_struct = &*(lp.0 as *const CREATESTRUCTW);
        let app = create_struct.lpCreateParams as *mut App;

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, app as isize);
        (*app).hwnd = hwnd;
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;

    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }

    let app = &mut *ptr;

    match msg {
        WM_COMMAND => {
            match (wp.0 & 0xffff) as i32 {
                ID_ACCEPT => {
                    app.stage = 1;
                    show_stage(app);
                }

                ID_DECLINE | ID_CLOSE => {
                    let _ = DestroyWindow(hwnd);
                }

                ID_BROWSE => {
                    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

                    if let Ok(dialog) =
                        CoCreateInstance::<_, IFileDialog>(
                            &FileOpenDialog,
                            None,
                            CLSCTX_INPROC_SERVER,
                        )
                    {
                        let _ = dialog.SetOptions(
                            FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM,
                        );

                        if dialog.Show(hwnd).is_ok() {
                            if let Ok(item) = dialog.GetResult() {
                                if let Ok(name) =
                                    item.GetDisplayName(SIGDN_FILESYSPATH)
                                {
                                    if let Ok(path) = name.to_string() {
                                        app.install_path = PathBuf::from(path);

                                        set_text(
                                            get_control(hwnd, ID_PATH),
                                            &app.install_path.to_string_lossy(),
                                        );
                                    }
                                }
                            }
                        }
                    }

                    CoUninitialize();
                }

                ID_INSTALL => {
                    let _ = EnableWindow(get_control(hwnd, ID_INSTALL), false);
                    let _ = EnableWindow(get_control(hwnd, ID_CLOSE), false);

                    set_text(
                        get_control(hwnd, ID_STATUS),
                        app.texts.installing,
                    );

                    let result = install(&app.install_path);

                    match result {
                        Ok(()) => {
                            let _ = SendMessageW(
                                get_control(hwnd, ID_PROGRESS),
                                PBM_SETPOS,
                                WPARAM(100),
                                LPARAM(0),
                            );

                            set_text(
                                get_control(hwnd, ID_STATUS),
                                app.texts.done,
                            );
                        }

                        Err(error) => {
                            set_text(
                                get_control(hwnd, ID_STATUS),
                                &format!("{}{}", app.texts.error, error),
                            );

                            let _ =
                                EnableWindow(get_control(hwnd, ID_INSTALL), true);
                        }
                    }

                    let _ = EnableWindow(get_control(hwnd, ID_CLOSE), true);
                }

                _ => {}
            }

            LRESULT(0)
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }

        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn install(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| error.to_string())?;

    fs::write(path.join("app.txt"), "Themes-Vault")
        .map_err(|error| error.to_string())?;

    let desktop = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join("Desktop");

    let shortcut = desktop.join("Themes-Vault.url");
    let target = path.to_string_lossy();

    let content = format!(
        "[InternetShortcut]\r\nURL=file:///{}\r\n",
        target.replace('\\', "/")
    );

    fs::write(shortcut, content).map_err(|error| error.to_string())?;

    Ok(())
}

fn main() -> windows::core::Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let instance = GetModuleHandleW(None)?;
        let lang = detect_lang();
        let text = texts(lang);

        let mut app = Box::new(App {
            stage: 0,
            install_path: std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_default()
                .join("Themes-Vault"),
            texts: text,
            hwnd: HWND(null_mut()),
        });

        let class = w!("ThemesVaultSetupWindow");

        let window_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };

        RegisterClassW(&window_class);

        let title = wide(text.title);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            520,
            390,
            None,
            None,
            Some(instance.into()),
            Some(&mut *app as *mut App as *const _),
        )?;

        app.hwnd = hwnd;

        let title_control = control(
            hwnd,
            w!("STATIC"),
            text.license_title,
            2000,
            WINDOW_STYLE(0),
            20,
            18,
            460,
            28,
        );

        let font = CreateFontW(
            24,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            DEFAULT_PITCH,
            w!("Segoe UI"),
        );

        let _ = SendMessageW(
            title_control,
            WM_SETFONT,
            WPARAM(font.0 as usize),
            LPARAM(1),
        );

        control(
            hwnd,
            w!("STATIC"),
            text.license_desc,
            ID_DESCRIPTION,
            WINDOW_STYLE(0),
            20,
            52,
            460,
            28,
        );

        let license_control = control(
            hwnd,
            w!("EDIT"),
            text.license,
            ID_LICENSE,
            WS_BORDER
                | ES_MULTILINE
                | ES_AUTOVSCROLL
                | ES_READONLY
                | WS_VSCROLL,
            20,
            85,
            460,
            205,
        );

        let _ = SendMessageW(
            license_control,
            WM_SETFONT,
            WPARAM(GetStockObject(DEFAULT_GUI_FONT).0 as usize),
            LPARAM(1),
        );

        control(
            hwnd,
            w!("BUTTON"),
            text.accept,
            ID_ACCEPT,
            BS_DEFPUSHBUTTON,
            245,
            305,
            110,
            32,
        );

        control(
            hwnd,
            w!("BUTTON"),
            text.decline,
            ID_DECLINE,
            WINDOW_STYLE(0),
            365,
            305,
            110,
            32,
        );

        control(
            hwnd,
            w!("EDIT"),
            "",
            ID_PATH,
            WS_BORDER | ES_AUTOHSCROLL | ES_READONLY,
            20,
            100,
            350,
            25,
        );

        control(
            hwnd,
            w!("BUTTON"),
            text.browse,
            ID_BROWSE,
            WINDOW_STYLE(0),
            380,
            99,
            100,
            27,
        );

        control(
            hwnd,
            PROGRESS_CLASSW,
            "",
            ID_PROGRESS,
            WINDOW_STYLE(0),
            20,
            145,
            460,
            20,
        );

        control(
            hwnd,
            w!("STATIC"),
            "",
            ID_STATUS,
            WINDOW_STYLE(0),
            20,
            180,
            460,
            25,
        );

        control(
            hwnd,
            w!("BUTTON"),
            text.install,
            ID_INSTALL,
            BS_DEFPUSHBUTTON,
            245,
            305,
            110,
            32,
        );

        control(
            hwnd,
            w!("BUTTON"),
            text.close,
            ID_CLOSE,
            WINDOW_STYLE(0),
            365,
            305,
            110,
            32,
        );

        show_stage(&app);

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);

        let mut msg = MSG::default();

        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        CoUninitialize();
    }

    Ok(())
}

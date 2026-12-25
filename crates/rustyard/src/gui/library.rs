use super::*;
use iced::widget::column;

const UPDATE_SLOT: f32 = 76.0;
const AUTO_UPDATE_SLOT: f32 = 112.0;
const STAR_SLOT: f32 = 76.0;

fn slot<'a>(width: f32, content: Option<Element<'a, Message>>) -> Element<'a, Message> {
    match content {
        Some(c) => container(c).width(width).align_x(Alignment::End).into(),
        None => Space::new().width(width).into(),
    }
}

fn notice<'a>(
    headline: String,
    aside: Option<String>,
    act: Option<(String, Option<Message>)>,
    detail: Option<String>,
) -> Element<'a, Message> {
    let action: Option<Element<'a, Message>> = act.map(|(label, message)| {
        let link = button(text(format!("{label} \u{2192}")).size(13).font(style::SEMIBOLD))
            .padding(0)
            .style(style::link)
            .on_press_maybe(message);
        match detail {
            Some(d) => tooltip(
                link,
                container(text(d).size(12))
                    .padding([7, 10])
                    .max_width(360)
                    .style(style::hint),
                tooltip::Position::Bottom,
            )
            .gap(8)
            .snap_within_viewport(true)
            .into(),
            None => link.into(),
        }
    });
    container(
        row![
            container(Space::new()).width(7).height(7).style(style::mark),
            text(headline).size(13).font(style::SEMIBOLD),
            aside.map(|a| muted(a).size(13)),
            action.map(|a| container(a).padding(iced::Padding::ZERO.left(6))),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([7, 16])
    .style(style::notice)
    .into()
}

impl Rustyard {
    pub(super) fn own_update_row(&self) -> Option<Element<'_, Message>> {
        let head = self.own_update_head()?;
        Some(match &self.own_run {
            Some(run) => column![head, run.view()].spacing(12).into(),
            None => head,
        })
    }

    fn own_update_head(&self) -> Option<Element<'_, Message>> {
        if self.own_update == OwnUpdate::Done {
            let restart = self.busy.is_empty().then_some(Message::Restart);
            return Some(notice(
                "Rustyard 已更新".into(),
                None,
                Some(("重启".into(), restart)),
                None,
            ));
        }
        let new = version::display(&self.own_release()?.version);
        let running = self.own_update == OwnUpdate::Running;
        let headline = format!("Rustyard {new} 已发布");
        let have = format!("当前版本 {VERSION}");
        let Some(managed) = self.own_managed() else {
            let act = (!running).then(|| ("更新".to_string(), Some(Message::UpdateSelf)));
            return Some(notice(headline, Some(have), act, None));
        };
        let mut why = managed.advice.to_string();
        if managed.admin && managed.package.is_some() {
            why.push_str(" macOS 会要求输入管理员密码来完成替换。");
        }
        let (act, detail) = match (managed.package, &managed.command) {
            (Some((manager, _)), command) => (
                (!running).then(|| (format!("使用 {} 更新", manager.label()), Some(Message::UpdateSelf))),
                match command {
                    Some(c) => format!("{why}\n运行 {c}"),
                    None => why,
                },
            ),
            (None, Some(command)) => (
                Some(("复制更新命令".to_string(), Some(Message::Copy(command.clone())))),
                format!("{why}\n{command}"),
            ),
            (None, None) => (
                Some((
                    "打开发布页".to_string(),
                    Some(Message::Url(self_update::RELEASES.into())),
                )),
                why,
            ),
        };
        Some(notice(headline, Some(have), act, Some(detail)))
    }

    pub(super) fn replaced<'a>(&self, r: &'a Receipt) -> Element<'a, Message> {
        let names = |mode| {
            let v: Vec<&str> = r
                .replaces
                .iter()
                .filter(|t| t.mode == mode)
                .map(|t| t.command.as_str())
                .collect();
            (!v.is_empty()).then(|| v.join(", "))
        };
        let mut line = row![].spacing(8).align_y(Alignment::Center);
        if let Some(n) = names(NameMode::Redirect) {
            line = line.push(muted(format!("替代 {n} 个：旧名称将打开 {}。", r.name)).size(12));
        }
        if let Some(n) = names(NameMode::Retire) {
            line = line.push(muted(format!("替代 {n} 个：旧名称已停用。")).size(12));
        }
        if !self.busy.contains_key(&r.id) {
            line = line.push(
                button(text("撤销").size(12))
                    .padding(0)
                    .style(style::link)
                    .on_press(Message::Restore(r.id.clone())),
            );
        }
        line.into()
    }

    pub(super) fn installed_shown(&self) -> Vec<&Receipt> {
        let q = self.installed_query.trim().to_lowercase();
        let mut shown: Vec<&Receipt> = self
            .receipts
            .iter()
            .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q) || r.id.contains(&q))
            .collect();
        let waiting = |r: &Receipt| !self.updates().iter().any(|u| u.id == r.id);
        shown.sort_by_key(|r| (waiting(r), r.name.to_lowercase()));
        shown
    }

    fn unmanaged_apps(&self) -> Option<Element<'_, Message>> {
        let q = self.installed_query.trim().to_lowercase();
        let mut apps: Vec<(&App, &oxidize::Present)> = self
            .present
            .iter()
            .filter(|p| self.unmanaged(&p.id).is_some())
            .filter_map(|p| Some((self.index.app(&p.id)?, p)))
            .filter(|(a, _)| q.is_empty() || a.manifest.name.to_lowercase().contains(&q) || a.id().contains(&q))
            .collect();
        apps.sort_by_key(|(a, _)| a.manifest.name.to_lowercase());
        let rows: Vec<Element<'_, Message>> = apps
            .into_iter()
            .map(|(app, here)| {
                let (id, name) = (app.id(), &app.manifest.name);
                let info = mouse_area(
                    row![
                        self.framed(id, name, 40.0),
                        column![
                            text(name.clone()).size(15).font(style::SEMIBOLD),
                            muted(format!("{} 包 `{}`", here.manager.label(), here.package)).size(12.5),
                        ]
                        .spacing(3)
                        .width(FILL)
                    ]
                    .spacing(14)
                    .align_y(Alignment::Center),
                )
                .interaction(mouse::Interaction::Pointer)
                .on_press(Message::Open(id.to_string()));
                let action: Element<'_, Message> = match self.busy_label(id) {
                    Some(s) => muted(s).size(13).into(),
                    None => small("管理", style::secondary)
                        .on_press(Message::Install(vec![id.to_string()], Intent::Copy))
                        .into(),
                };
                row![info, action].spacing(16).align_y(Alignment::Center).into()
            })
            .collect();
        (!rows.is_empty()).then(|| {
            column![
                column![
                    text("本机也已安装").size(17).font(style::SEMIBOLD),
                    muted("你从应用商店安装但未经 Rustyard 管理的应用。管理其中一个即可在此更新或卸载，不会重新安装。")
                        .size(13.5),
                ]
                .spacing(2),
                list(rows, [12, 8]),
            ]
            .spacing(12)
            .into()
        })
    }

    pub(super) fn installed<'a>(&'a self) -> Element<'a, Message> {
        let sub = match self.receipts.len() {
            0 => "Rustyard 安装的应用，可直接打开、更新或卸载。".to_string(),
            1 => "Rustyard 管理 1 个应用。".to_string(),
            n => format!("Rustyard 管理 {n} 个应用。"),
        };
        let check = button(
            text(if self.syncing {
                "正在检查…"
            } else {
                "检查更新"
            })
            .size(13.5)
            .font(style::MEDIUM)
            .align_y(Alignment::Center),
        )
        .height(36)
        .padding([0, 14])
        .style(style::secondary)
        .on_press_maybe((!self.syncing).then_some(Message::Sync));
        let mut top = row![heading("我的应用", sub), Space::new().width(FILL), check]
            .spacing(10)
            .align_y(Alignment::End);
        if self.receipts.len() > 1 {
            top = top.push(
                text_input("筛选已安装应用", &self.installed_query)
                    .on_input(Message::FilterInstalled)
                    .padding([9, 14])
                    .size(14)
                    .width(240)
                    .style(style::search),
            );
        }
        let waiting: Vec<String> = self
            .updates()
            .iter()
            .filter(|u| self.receipt(&u.id).is_some())
            .map(|u| u.id.clone())
            .collect();
        let mut col = column![top, self.own_update_row()].spacing(22);
        if !waiting.is_empty() {
            let names: Vec<String> = self
                .updates()
                .iter()
                .filter(|u| waiting.contains(&u.id))
                .map(|u| u.name.clone())
                .collect();
            let shown = names.iter().take(4).cloned().collect::<Vec<_>>().join(", ");
            let rest = names.len().saturating_sub(4);
            let title = match waiting.len() {
                1 => "1 个更新就绪".to_string(),
                n => format!("{n} 个更新就绪"),
            };
            col = col.push(
                container(
                    row![
                        column![
                            text(title).size(17).font(style::SEMIBOLD),
                            muted(if rest > 0 {
                                format!("{shown} 及另外 {rest} 个")
                            } else {
                                shown
                            })
                            .size(13.5),
                        ]
                        .spacing(2)
                        .width(FILL),
                        button(
                            text(if waiting.len() == 1 { "更新" } else { "全部更新" })
                                .size(14)
                                .font(style::SEMIBOLD)
                                .height(FILL)
                                .align_y(Alignment::Center),
                        )
                        .height(40)
                        .padding([0, 20])
                        .style(style::primary)
                        .on_press(Message::Install(waiting, Intent::Update)),
                    ]
                    .spacing(16)
                    .align_y(Alignment::Center),
                )
                .padding([16, 20])
                .width(FILL)
                .style(style::callout(true)),
            );
        }
        let unmanaged = self.unmanaged_apps();
        if self.receipts.is_empty() {
            if unmanaged.is_some() {
                return col.push(unmanaged).into();
            }
            return col
                .push(empty(
                    "尚未安装任何应用",
                    "通过 Rustyard 安装的应用会显示在这里，可打开、更新或卸载。",
                    Some(("浏览应用商店", Message::Nav(Page::Discover))),
                ))
                .into();
        }
        let shown = self.installed_shown();
        if shown.is_empty() {
            col = col.push(muted(format!("没有匹配“{}”的已安装应用。", self.installed_query)).size(14));
        }
        let mut list_rows = Vec::new();
        for r in shown {
            let update = self.updates().iter().find(|u| u.id == r.id);
            let package = matches!(r.method, Method::Package { .. });
            let mut actions = row![].spacing(8).align_y(Alignment::Center);
            match self.busy_label(&r.id) {
                Some(s) => actions = actions.push(muted(s).size(13)),
                None => {
                    let id = r.id.clone();
                    let auto = self.config.auto_update.contains(&r.id);
                    let can_auto = match r.method {
                        Method::Managed { .. } => true,
                        Method::Assisted { .. } => auto,
                        Method::Package { .. } => false,
                    };
                    actions = actions.push(slot(
                        AUTO_UPDATE_SLOT,
                        if package {
                            Some(
                                small("停止管理", style::quiet)
                                    .padding(0)
                                    .on_press(Message::StopManaging(id))
                                    .into(),
                            )
                        } else {
                            can_auto.then(|| {
                                checkbox(auto)
                                    .label("自动更新")
                                    .text_size(12.5)
                                    .on_toggle(move |on| Message::AutoUpdate(id.clone(), on))
                                    .into()
                            })
                        },
                    ));
                    actions = actions.push(slot(
                        STAR_SLOT,
                        self.index.app(&r.id).map(|app| {
                            button(self.stars(app.meta.stars))
                                .padding([4, 6])
                                .style(style::quiet)
                                .on_press(Message::Url(app.manifest.repository.clone()))
                                .into()
                        }),
                    ));
                    actions = actions.push(slot(
                        UPDATE_SLOT,
                        (update.is_some() || package).then(|| {
                            small("更新", if package { style::secondary } else { style::primary })
                                .on_press(Message::Install(vec![r.id.clone()], Intent::Update))
                                .into()
                        }),
                    ));
                    actions = actions
                        .push(small("打开", style::secondary).on_press(Message::Launch(r.id.clone())))
                        .push(small("卸载", style::quiet).on_press(Message::AskUninstall(r.id.clone())));
                }
            }
            let mut name = row![
                text(r.name.clone()).size(15).font(style::SEMIBOLD),
                faint(version::display(&r.version).to_string())
                    .size(12)
                    .font(style::MONO),
            ]
            .spacing(10)
            .align_y(Alignment::Center);
            if let Some(u) = update {
                name = name.push(pill(format!("{} 个可用", version::display(&u.latest)), Tone::Rust));
            }
            let checked = match r.verification {
                Verification::PackageManager => None,
                v if v.is_verified() => Some("已验证"),
                _ => Some("未验证"),
            };
            let how = rich_text![
                span::<(), _>(r.method.label()),
                span(if checked.is_some() { " · " } else { "" }),
                span(checked.unwrap_or_default()).color(style::tone(&self.theme(), verification_tone(r.verification))),
            ]
            .size(12.5)
            .wrapping(text::Wrapping::None)
            .style(|t: &Theme| text::Style {
                color: Some(style::muted(t)),
            });
            let info = mouse_area(
                row![
                    self.framed(&r.id, &r.name, 40.0),
                    column![
                        name,
                        how,
                        (!r.replaces.is_empty()).then(|| self.replaced(r)),
                        self.index
                            .block(&r.id, Some(&r.version), r.sha256.as_deref())
                            .map(|b| row![
                                badge("已被 Rustyard 下架", Tone::Danger),
                                text(format!("{} 将其卸载。", b.reason)).size(12),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center)),
                    ]
                    .spacing(3)
                    .width(FILL)
                ]
                .spacing(14)
                .align_y(Alignment::Center),
            )
            .interaction(mouse::Interaction::Pointer)
            .on_press(Message::Open(r.id.clone()));
            list_rows.push(row![info, actions].spacing(16).align_y(Alignment::Center).into());
        }
        if !list_rows.is_empty() {
            col = col.push(list(list_rows, [12, 8]));
        }
        col = col.push(unmanaged);
        if !pathenv::bin_on_path(&self.paths) && self.receipts.iter().any(|r| !r.executables.is_empty()) {
            col = col.push(
                row![
                    muted(format!(
                        "终端程序位于 {}，但尚未加入 PATH。",
                        self.paths.bin.display()
                    ))
                    .size(13)
                    .width(FILL),
                    small("添加到 PATH", style::secondary).on_press(Message::AddPath)
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
            if let Some(s) = &self.path_status {
                col = col.push(muted(s.clone()).size(12.5));
            }
        } else if self.receipts.iter().any(|r| !r.executables.is_empty()) {
            col = col.push(
                faint(format!(
                    "命令行工具位于 {}，已加入 PATH。",
                    self.paths.bin.display()
                ))
                .size(12.5),
            );
        }
        col.into()
    }
}

use super::*;
use iced::widget::column;
use rustyard_core::credits;

impl Rustyard {
    pub(super) fn settings(&self) -> Element<'_, Message> {
        let segment = |label: &'static str, c: ThemeChoice| {
            button(text(label).size(13))
                .padding([5, 14])
                .style(style::segment(self.config.theme == c))
                .on_press(Message::SetTheme(c))
        };
        let segments = container(
            row![
                segment("跟随系统", ThemeChoice::System),
                segment("深色", ThemeChoice::Dark),
                segment("浅色", ThemeChoice::Light)
            ]
            .spacing(2),
        )
        .padding(3)
        .style(style::segments);
        let setting = |title: String, notes: Vec<text::Text<'static>>, control: Option<Element<'static, Message>>| {
            let mut info = column![text(title).size(14.5).font(style::SEMIBOLD)]
                .spacing(2)
                .width(FILL);
            for n in notes {
                info = info.push(n);
            }
            let mut r = row![info].spacing(16).align_y(Alignment::Center);
            if let Some(c) = control {
                r = r.push(c);
            }
            Element::from(r)
        };
        let mut labels: Vec<&str> = self.host.managers().iter().map(|m| m.label()).collect();
        labels.dedup();
        let managers = if labels.is_empty() {
            "none".to_string()
        } else {
            labels.join(", ")
        };
        let path_control: Element<'static, Message> = if pathenv::bin_on_path(&self.paths) {
            badge("已在 PATH", Tone::Patina)
        } else {
            button(text("添加到 PATH").size(13))
                .padding([6, 14])
                .style(style::secondary)
                .on_press(Message::AddPath)
                .into()
        };
        let mut path_notes = vec![faint(self.paths.bin.display().to_string()).size(12).font(style::MONO)];
        if let Some(s) = &self.path_status {
            path_notes.push(muted(s.clone()).size(12));
        }
        let start_menu = self.start_menu.map(|state| {
            let (what, action) = match state {
                Own::Missing | Own::Broken => ("Rustyard 不在开始菜单中。", Some(("添加到开始菜单", true))),
                Own::Here => ("Rustyard 已在开始菜单中。", Some(("移除", false))),
                Own::Elsewhere => (
                    "开始菜单打开的是另一个 Rustyard 副本。",
                    Some(("使用此副本", true)),
                ),
                Own::Scoop => ("Scoop 已将 Rustyard 放在开始菜单的 Scoop Apps 下。", None),
            };
            setting(
                "开始菜单".into(),
                vec![muted(what).size(12)],
                action.map(|(label, on)| {
                    button(text(label).size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press(Message::StartMenu(on))
                        .into()
                }),
            )
        });
        let choice = self.config.install_with;
        let missing = choice.filter(|m| !self.host.has(*m));
        let mut tools = Manager::tools(self.host.managers());
        tools.extend(missing);
        let way = |label: &'static str, to: Option<Manager>| {
            let chosen = match (choice, to) {
                (Some(a), Some(b)) => a.same_tool(b),
                (a, b) => a.is_none() && b.is_none(),
            };
            button(text(label).size(13))
                .padding([5, 14])
                .style(style::segment(chosen))
                .on_press(Message::InstallWith(to))
        };
        let mut ways = row![way("直接下载", None)].spacing(2);
        for m in tools {
            ways = ways.push(way(m.label(), Some(m)));
        }
        let about = match (choice, missing) {
            (None, _) => "Rustyard 直接从项目下载；如有校验和，会校验文件。".to_string(),
            (_, Some(m)) => format!("本机未安装 {}，因此应用会直接下载。", m.label()),
            (Some(m), _) => format!(
                "{0} 负责下载和校验，而不是 Rustyard。若 {0} 没有该应用，则改为直接下载；Rustyard 安装前会提示你。{1}",
                m.label(),
                if m == Manager::Cargo { " Cargo 会从源码构建应用，速度较慢。" } else { "" }
            ),
        };
        let install_with = column![
            setting(
                "新应用安装方式".into(),
                vec![muted(format!("{about} 已安装的应用不会被更改。")).size(12)],
                None,
            ),
            container(ways.wrap()).padding(3).style(style::segments),
        ]
        .spacing(10);
        let mut installation = vec![
            install_with.into(),
            setting(
                "使用本机上的包管理器".into(),
                vec![
                    muted(format!(
                        "无法直接下载时使用。已找到：{managers}。Rustyard 从不安装包管理器。"
                    ))
                    .size(12),
                ],
                Some(
                    checkbox(self.config.use_package_managers)
                        .on_toggle(Message::UsePackageManagers)
                        .into(),
                ),
            ),
            setting("安装位置".into(), path_notes, Some(path_control)),
        ];
        installation.extend(start_menu);
        let auto_update: Element<'static, Message> = match self.own_managed() {
            Some(m) => setting("更新".into(), vec![muted(m.sentence()).size(12)], None),
            None => setting(
                "自动更新 Rustyard".into(),
                vec![muted("Rustyard 发布新版本时自动安装。").size(12)],
                Some(
                    checkbox(self.config.auto_update.contains(self_update::ID))
                        .on_toggle(|on| Message::AutoUpdate(self_update::ID.into(), on))
                        .into(),
                ),
            ),
        };
        column![
            heading(
                "设置",
                "Rustyard 无账号、无遥测、无后台服务。"
            ),
            Space::new().height(4),
            caps("外观"),
            group(vec![setting("主题".into(), vec![], Some(segments.into()))]),
            Space::new().height(4),
            caps("Rust 替换"),
            group(vec![setting(
                "重新体验 Rust 替换向导".into(),
                vec![muted("查找本机有 Rust 替代版本的程序，并选择要替换的项目。").size(12)],
                Some(
                    button(text("开始").size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press(Message::Onboard(onboard::Act::Open))
                        .into()
                ),
            )]),
            Space::new().height(4),
            caps("安装"),
            group(installation),
            Space::new().height(4),
            caps("软件源"),
            group(vec![setting(
                format!("{} 个应用", self.index.apps.len()),
                vec![
                    muted(format!(
                        "{}，生成于 {}",
                        capitalize(&self.sync_status),
                        dates::day(&self.index.generated_at).as_deref().unwrap_or("–")
                    ))
                    .size(12),
                    faint(self.config.registry_url.clone()).size(11).font(style::MONO),
                ],
                Some(
                    button(text(if self.syncing { "正在同步…" } else { "立即同步" }).size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press_maybe((!self.syncing).then_some(Message::Sync))
                        .into()
                ),
            )]),
            Space::new().height(4),
            caps("关于"),
            group(vec![
                auto_update,
                setting(
                    "做了个 Rust 应用？".into(),
                    vec![muted("把你的工具移植到 Rust 并收录到 Rustyard。").size(12)],
                    Some(
                        button(text("如何收录你的应用 →").size(13).font(style::SEMIBOLD))
                            .padding(0)
                            .style(style::link)
                            .on_press(Message::Nav(Page::Port))
                            .into()
                    ),
                ),
                setting(
                    "有问题或建议？".into(),
                    vec![muted("获取帮助、推荐应用，或与其他用户交流。").size(12)],
                    Some(
                        button(text("加入我们的 Discord →").size(13).font(style::SEMIBOLD))
                            .padding(0)
                            .style(style::link)
                            .on_press(Message::Url(DISCORD.to_string()))
                            .into()
                    ),
                ),
                setting(
                    format!("Rustyard {VERSION}"),
                    vec![
                        muted(format!("MIT 许可证 · {}", self.host.platform)).size(12),
                        faint(self.paths.data.display().to_string()).size(11).font(style::MONO),
                        // EXTERNAL: CC-BY 4.0 asks for credit where the logo is distributed.
                        faint(
                            "Rust logo © Rust Foundation, CC-BY 4.0, from rust-lang/rust-artwork (converted to PNG and recoloured). \
                             Rustyard is not affiliated with or endorsed by the Rust Foundation."
                        )
                        .size(11),
                        faint("Vercel 的 Geist 与 Geist Mono 字体，SIL Open Font License 1.1。").size(11),
                    ],
                    Some(star("给 Rustyard 加星", REPO).into()),
                ),
                self.credits(),
            ]),
        ]
        .spacing(12)
        .into()
    }

    fn credits(&self) -> Element<'static, Message> {
        let link = |label: &'static str, url: &'static str| {
            button(text(label).size(12))
                .padding(0)
                .style(style::link)
                .on_press(Message::Url(url.into()))
        };
        let mut people = column![
            text("作者").size(14.5).font(style::SEMIBOLD),
            muted(credits::summary()).size(12)
        ]
        .spacing(6);
        for p in credits::PEOPLE {
            let mut r = row![text(p.name).size(13).width(180)]
                .spacing(12)
                .align_y(Alignment::Center);
            if let Some(l) = p.linkedin {
                r = r.push(link("LinkedIn", l));
            }
            r = r.push(link("GitHub", p.github));
            people = people.push(r);
        }
        people.into()
    }
}

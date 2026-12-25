use super::*;
use iced::widget::column;

impl Rustyard {
    pub(super) fn port_view(&self) -> Element<'_, Message> {
        let code = |lines: &[&str]| -> Element<'_, Message> {
            container(Column::with_children(lines.iter().map(|l| {
                text(l.to_string()).size(12.5).font(style::MONO).line_height(1.8).into()
            })))
            .padding([12, 18])
            .width(FILL)
            .style(style::code)
            .into()
        };
        let step = |n: &str, title_: &'static str, body: &'static str, extra: Option<Element<'static, Message>>| {
            let mut words = column![text(title_).size(15).font(style::SEMIBOLD), muted(body).size(13.5)]
                .spacing(3)
                .width(FILL);
            if let Some(e) = extra {
                words = words.push(Space::new().height(8)).push(e);
            }
            column![
                row![
                    text(n.to_string())
                        .size(22)
                        .font(style::MONO)
                        .line_height(1.3)
                        .width(28)
                        .style(|t: &Theme| text::Style {
                            color: Some(style::accent(t)),
                        }),
                    words,
                ]
                .spacing(18)
                .padding([16, 2]),
                hairline(),
            ]
        };
        let link = |label: &'static str, url: &'static str| {
            button(text(format!("{label} \u{2192}")).size(14).font(style::SEMIBOLD))
                .padding(0)
                .style(style::link)
                .on_press(Message::Url(url.into()))
        };
        column![
            heading(
                "把你的应用迁移到 Rust",
                "用 Rust 重写你做的工具，展示给所有寻找更快替代方案的人。"
            ),
            column![
                caps("1 · 移植到 Rust"),
                muted("Rust Anything 是第三方开源工具（MIT）。它录制现有程序的行为，用相同输入回放 Rust 移植版并展示差异，便于逐步重写。它在本机运行且无需账号。Rustyard 不为其背书，运行前请阅读它的说明。")
                    .size(13.5),
                code(&["cargo install rust-anything", "rust-anything doctor", "rust-anything analyze ."]),
                muted("`analyze` 会排出优先移植顺序；你的编码代理编写 Rust，`diff` 和 `gate` 会对照录制结果检查。通过仅覆盖测试过的输入。").size(13.5),
                link("GitHub 上的 Rust Anything", RUST_ANYTHING),
            ]
            .spacing(12),
            column![
                caps("2 · 收录到 Rustyard"),
                Space::new().height(10),
                hairline(),
                step("1", "发布 Release", "一个公开的 GitHub 仓库，主要使用 Rust，每次发布为各平台提供预构建包（zip 或 tar.gz）。添加 SHA-256 校验文件后，安装会显示为已验证。", None),
                step("2", "编写清单", "只需在 registry/apps/<id>.toml 写几行 TOML，无需脚本：Rustyard 只负责下载和解压。", Some(code(&[
                    "name = \"mytool\"",
                    "repository = \"https://github.com/you/mytool\"",
                    "category = \"terminal\"",
                    "alternatives_to = [\"grep\"]",
                ]))),
                step("3", "在本机检查", "软件源工具会解析全部六个平台的最新版本，并提示缺少什么。", Some(code(&["rustyard-registry validate registry"]))),
                step("4", "提交 Pull Request", "合并后，软件源构建会收录它，所有 Rustyard 将在下次同步时看到。", None),
            ],
            link("贡献指南", CONTRIBUTING),
        ]
        .spacing(22)
        .into()
    }

    pub(super) fn oxidize_view(&self) -> Element<'_, Message> {
        let scanned = self.found.is_some();
        let mut top = row![
            container(heading(
                self.oxidize_label(),
                "本机已有 Rust 版本的程序，以及各自可替换的旧程序。"
            ))
            .width(FILL),
        ]
        .spacing(16)
        .align_y(Alignment::End);
        top = top.push(
            button(
                text("带我操作")
                    .size(13.5)
                    .font(style::MEDIUM)
                    .align_y(Alignment::Center),
            )
            .height(34)
            .padding([0, 14])
            .style(style::primary)
            .on_press(Message::Onboard(onboard::Act::Open)),
        );
        if scanned {
            top = top.push(
                button(
                    text("重新扫描")
                        .size(13.5)
                        .font(style::MEDIUM)
                        .align_y(Alignment::Center),
                )
                .height(34)
                .padding([0, 14])
                .style(style::secondary)
                .on_press(Message::Scan),
            );
        }
        let note = container(
            faint(
                "The scan checks programs on your PATH and in your app menu, and runs only on this computer. \
                 Replacing changes what the old name opens; the old program stays installed.",
            )
            .size(12.5),
        )
        .max_width(620);
        let col = column![column![top, note].spacing(12)].spacing(22);
        let Some(found) = &self.found else {
            return col
                .push(panel(
                    row![
                        muted("找出你常用且已有 Rust 替代版本的程序。")
                            .size(14)
                            .width(FILL),
                        button(
                            text("扫描本机")
                                .size(13.5)
                                .font(style::MEDIUM)
                                .align_y(Alignment::Center)
                        )
                        .height(36)
                        .padding([0, 16])
                        .style(style::primary)
                        .on_press(Message::Scan),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                ))
                .into();
        };
        if found.is_empty() {
            return col
                .push(panel(
                    muted("软件源记录的程序均不在本机上。").size(14),
                ))
                .into();
        }
        let os = self.host.platform.os;
        let mut groups = column![].spacing(10);
        for f in found {
            let mut alts = column![].spacing(4);
            for (id, rel, notes) in &f.alternatives {
                let Some(app) = self.index.app(id) else { continue };
                let installed = self.receipt(id).is_some();
                let available = app.supports(os) && app.manifest.kind == Kind::Application;
                let picked = self.picked.contains(id);
                let pick: Element<'_, Message> = if available && !installed {
                    let id2 = id.clone();
                    checkbox(picked)
                        .size(18)
                        .on_toggle(move |on| Message::Pick(id2.clone(), on))
                        .into()
                } else {
                    Space::new().width(18).into()
                };
                let mut name = row![
                    text(app.manifest.name.clone()).size(15).font(style::SEMIBOLD),
                    fit(*rel),
                    self.stars(app.meta.stars),
                ]
                .spacing(10)
                .align_y(Alignment::Center);
                if installed || self.unmanaged(id).is_some() {
                    name = name.push(badge("已安装", Tone::Patina));
                }
                let mut info = column![name.wrap().vertical_spacing(4)].spacing(2).width(FILL);
                if let Some(n) = notes {
                    info = info.push(muted(n.clone()).size(13));
                }
                let trailing: Element<'_, Message> = if !available {
                    faint(format!("不适用于 {}", os.label())).size(12.5).into()
                } else {
                    button(text("详情").size(13).font(style::SEMIBOLD))
                        .padding(0)
                        .style(style::link)
                        .on_press(Message::Open(id.clone()))
                        .into()
                };
                let line = row![pick, self.framed(id, &app.manifest.name, 28.0), info, trailing]
                    .spacing(12)
                    .align_y(Alignment::Center);
                let press = if installed || !available {
                    Message::Open(id.clone())
                } else {
                    Message::Pick(id.clone(), !picked)
                };
                alts = alts.push(
                    button(line)
                        .width(FILL)
                        .padding([6, 8])
                        .style(style::pick_row)
                        .on_press(press),
                );
            }
            let partial: Vec<&App> = f.partial.iter().filter_map(|id| self.index.app(id)).collect();
            if !partial.is_empty() {
                let mut also = row![
                    pill("部分使用 Rust", Tone::Rust),
                    muted("也部分使用 Rust 编写：").size(12.5)
                ]
                .spacing(4)
                .align_y(Alignment::Center);
                for app in partial {
                    also = also.push(
                        button(text(app.manifest.name.clone()).size(12.5))
                            .padding([2, 6])
                            .style(style::quiet)
                            .on_press(Message::Open(app.id().to_string())),
                    );
                }
                alts = alts.push(container(also.wrap()).padding([4, 8]));
            }
            let program = column![
                text(f.incumbent.clone()).size(15).font(style::SEMIBOLD),
                faint(f.path.clone())
                    .size(12)
                    .font(style::MONO)
                    .wrapping(text::Wrapping::Glyph),
            ]
            .spacing(2)
            .width(220);
            groups = groups.push(
                container(
                    row![container(program).padding(iced::Padding::ZERO.top(6)), alts]
                        .spacing(20)
                        .padding([10, 16]),
                )
                .width(FILL)
                .style(style::card),
            );
        }
        col.push(groups).into()
    }

    pub(super) fn picked_ids(&self) -> Vec<String> {
        self.picked
            .iter()
            .filter(|id| self.receipt(id).is_none())
            .cloned()
            .collect()
    }

    pub(super) fn oxidize_bar(&self) -> Option<Element<'_, Message>> {
        if self.page != Page::Oxidize || self.detail.is_some() || self.found.as_ref().is_none_or(|f| f.is_empty()) {
            return None;
        }
        let ids = self.picked_ids();
        let n = ids.len();
        if n == 0 {
            return None;
        }
        let choice = |intent| Some(Message::Install(ids.clone(), intent));
        let summary = if n == 1 {
            text("已选 1 个替代方案").size(14).font(style::SEMIBOLD)
        } else {
            text(format!("已选 {n} 个替代方案")).size(14).font(style::SEMIBOLD)
        };
        let content = row![
            summary,
            faint("“替换”会让旧名称打开 Rust 版本；“安装副本”则两者并存。")
                .size(12.5)
                .width(FILL),
            button(
                text("安装副本")
                    .size(13.5)
                    .font(style::MEDIUM)
                    .align_y(Alignment::Center)
            )
            .height(36)
            .padding([0, 14])
            .style(style::secondary)
            .on_press_maybe(choice(Intent::Copy)),
            button(
                text("Replace")
                    .size(13.5)
                    .font(style::MEDIUM)
                    .align_y(Alignment::Center)
            )
            .height(36)
            .padding([0, 16])
            .style(style::primary)
            .on_press_maybe(choice(Intent::Replace)),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        Some(
            column![
                hairline(),
                container(container(content).width(FILL).max_width(PAGE_WIDTH))
                    .padding([14, PAGE_MARGIN as u16])
                    .center_x(FILL)
                    .style(style::bar),
            ]
            .into(),
        )
    }
}

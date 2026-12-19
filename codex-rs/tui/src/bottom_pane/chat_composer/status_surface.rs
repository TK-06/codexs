//! Separate persistent transcript context from the composer's transient hint row.
//! Measurement, rendering, and cursor placement share the same reserved status rectangle.
//! Shortcut help grows above the input, preserving status and close rows below it even when clipped.

use super::*;
use crate::bottom_pane::footer::max_left_width_for_right;
use crate::bottom_pane::footer::status_line_right_indicator_line;
use crate::line_truncation::truncate_line_with_ellipsis_if_overflow;
use ratatui::layout::Size;

impl ChatComposer {
    pub(crate) fn status_line_area(&self) -> Rect {
        self.footer.status_line_area.get()
    }

    pub(crate) fn status_line_content(&self) -> Option<&StatusLine> {
        self.footer.status_line_value.as_ref()
    }

    pub(super) fn mode_indicator_line(&self, show_cycle_hint: bool) -> Option<Line<'static>> {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if let Some(vim_mode) = self.vim_mode_indicator_span() {
            spans.push(vim_mode);
        }
        if let Some(indicators) = status_line_right_indicator_line(
            self.footer.collaboration_mode_indicator,
            self.footer.goal_status_indicator.as_ref(),
            self.footer.ide_context_active,
            show_cycle_hint,
        ) {
            if !spans.is_empty() {
                spans.push(" | ".dim());
            }
            spans.extend(indicators.spans);
        }
        if spans.is_empty() {
            None
        } else {
            Some(Line::from(spans))
        }
    }

    pub(crate) fn set_status_line(&mut self, status_line: Option<StatusLine>) -> bool {
        if self.footer.status_line_value == status_line {
            return false;
        }
        if status_line
            .as_ref()
            .is_some_and(|status| status.as_native().is_none())
        {
            self.effort_status_line_transition = None;
        }
        *self.footer.labeled_status_line.get_mut() = None;
        self.footer.status_line_value = status_line;
        true
    }

    pub(crate) fn set_status_line_enabled(&mut self, enabled: bool) -> bool {
        if self.footer.status_line_enabled == enabled {
            return false;
        }
        self.footer.status_line_enabled = enabled;
        true
    }

    pub(crate) fn set_side_conversation_context_label(&mut self, label: Option<String>) -> bool {
        if self.footer.side_conversation_context_label == label {
            return false;
        }
        self.footer.side_conversation_context_label = label;
        true
    }

    pub(super) fn visible_side_conversation_context_label(&self) -> Option<&str> {
        let label = self.footer.side_conversation_context_label.as_deref()?;
        if !label.ends_with(" to stop & leave") {
            return Some(label);
        }
        // Reconnects and handoffs own the keys. Replay-only threads still allow
        // navigation, even though they cannot accept new turns.
        let (without_stop, _) = label.rsplit_once(" · ")?;
        if self.popup_active()
            || self.footer.hint_override.is_some()
            || self
                .popups
                .restricted_input_mode
                .is_some_and(|mode| mode == RestrictedInputMode::Disconnected || mode.is_handoff())
        {
            if let Some((context, cycle)) = without_stop.rsplit_once(" · ")
                && cycle.ends_with(" to cycle")
            {
                return Some(context);
            }
            return Some(without_stop);
        }
        // Match the empty-composer check for leaving, including uncommitted typing.
        if !self.is_empty() || self.is_in_paste_burst() {
            return Some(without_stop);
        }
        Some(label)
    }

    pub(super) fn status_surface_height(
        &self,
        mut bounds: Size,
        options: ComposerRenderOptions<'_>,
    ) -> u16 {
        // Command output keeps its existing single-row contract and clipping budget.
        if self.command_width_enabled {
            return u16::from(self.footer.status_line_enabled);
        }
        let focus = options.status_line_focus();
        if focus == StatusLineFocus::Focused && self.active_status_transition().is_some() {
            bounds.height = bounds.height.min(1);
        }
        self.with_status_surface_content(focus, |status| {
            status.map_or(0, |status| status.height(bounds))
        })
    }

    pub(super) fn hint_footer_props(&self) -> FooterProps {
        let mut props = self.footer_props();
        if props.status_line_enabled {
            props.status_line_enabled = false;
            props.status_line_value = None;
            props.active_agent_label = None;
        }
        props
    }

    pub(super) fn with_status_surface_content<T>(
        &self,
        focus: StatusLineFocus,
        use_status: impl FnOnce(Option<&StatusLine>) -> T,
    ) -> T {
        if !self.footer.status_line_enabled {
            return use_status(None);
        }
        let status = self.footer.status_line_value.as_ref();
        if status.is_some_and(|status| status.as_native().is_none())
            || self.footer.active_agent_label.is_none()
            || focus == StatusLineFocus::Unfocused
        {
            return use_status(status);
        }
        let mut props = self.footer_props();
        // The viewed agent belongs to native status even during a transient composer hint.
        props.mode = FooterMode::ComposerHasDraft;
        props.is_task_running = false;
        let next = passive_footer_status_line(&props);
        let mut labeled = self.footer.labeled_status_line.borrow_mut();
        // Preserve wrapped rows while the effective line, including the label style, stays equal.
        if *labeled != next {
            *labeled = next;
        }
        use_status(labeled.as_ref())
    }

    fn active_status_transition(&self) -> Option<&EffortStatusLineTransition> {
        self.effort_status_line_transition
            .as_ref()
            .filter(|transition| !transition.is_finished())
    }

    pub(super) fn render_status_surface(
        &self,
        area: Rect,
        buf: &mut Buffer,
        options: ComposerRenderOptions<'_>,
    ) {
        self.footer.status_line_area.set(area);
        if area.is_empty() {
            return;
        }
        if self.command_width_enabled {
            self.render_command_status_surface(area, buf, options);
            return;
        }
        let focus = options.status_line_focus();
        self.with_status_surface_content(focus, |status| {
            if focus == StatusLineFocus::Focused
                && let Some(transition) = self.active_status_transition()
            {
                let target = status.and_then(StatusLine::as_native).cloned();
                if let Some(frame) = transition.render_line(target, area.width) {
                    StatusLine::from(frame).render(area, buf, focus);
                }
                if let Some(requester) = &self.frame_requester {
                    requester.schedule_frame_in(EFFORT_STATUS_LINE_FRAME_TICK);
                }
            } else if let Some(status) = status {
                status.render(area, buf, focus);
            }
        });
    }

    fn render_command_status_surface(
        &self,
        area: Rect,
        buf: &mut Buffer,
        options: ComposerRenderOptions<'_>,
    ) {
        let mut props = self.footer_props();
        let show_cycle_hint = !props.is_task_running
            && !self.blocks_direct_input
            && self.draft.input_enabled
            && !self.popup_active()
            && matches!(
                props.mode,
                FooterMode::ComposerEmpty | FooterMode::ComposerHasDraft
            )
            && options.footer.is_none_or(|footer| !footer.is_interactive);
        // Persistent context is independent of help, queue, search, and quit modes.
        props.mode = FooterMode::ComposerHasDraft;
        props.is_task_running = false;
        let line = passive_footer_status_line(&props)
            .and_then(|status| status.as_native().cloned());
        let full = self.mode_indicator_line(show_cycle_hint);
        let left_width = line
            .as_ref()
            .map_or(/*default*/ 0, |line| line.width() as u16);
        let full_width = full
            .as_ref()
            .map_or(/*default*/ 0, |line| line.width() as u16);
        let right = if full_width <= inset_footer_hint_area(area).width
            && can_show_left_with_context(area, left_width, full_width)
        {
            full
        } else {
            self.mode_indicator_line(/*show_cycle_hint*/ false)
        };
        let right_width = right
            .as_ref()
            .map_or(/*default*/ 0, |line| line.width() as u16);
        let width = max_left_width_for_right(area, right_width)
            .unwrap_or_else(|| inset_footer_hint_area(area).width);
        // Measure the maximum command capacity of the same compact-mode layout
        // used when a longer line no longer fits with the full cycle hint.
        let compact_width = self
            .mode_indicator_line(false)
            .map_or(0, |line| line.width() as u16);
        let command_width = max_left_width_for_right(area, compact_width)
            .unwrap_or_else(|| inset_footer_hint_area(area).width);
        self.record_command_width(area.width, command_width, &props);
        let transition = self
            .effort_status_line_transition
            .as_ref()
            .filter(|transition| !transition.is_finished());
        if let Some(transition) = transition {
            if let Some(line) = transition.render_line(line, width) {
                render_footer_line(
                    area,
                    buf,
                    truncate_line_with_ellipsis_if_overflow(line.line, usize::from(width)),
                );
            }
        } else if let Some(line) = line {
            let mut content = inset_footer_hint_area(area);
            content.width = content.width.min(width);
            StatusLine::from(line).render(content, buf, options.status_line_focus());
        }
        if let Some(right) = right {
            render_context_right(area, buf, &right);
        }
        if transition.is_some()
            && let Some(frame_requester) = &self.frame_requester
        {
            frame_requester.schedule_frame_in(EFFORT_STATUS_LINE_FRAME_TICK);
        }
    }

}

impl ComposerRenderOptions<'_> {
    fn status_line_focus(self) -> StatusLineFocus {
        if self.unfocused {
            StatusLineFocus::Unfocused
        } else {
            StatusLineFocus::Focused
        }
    }
}

#[cfg(test)]
#[path = "status_surface_tests.rs"]
mod tests;

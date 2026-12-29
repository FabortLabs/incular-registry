# What is ported

The registries below came first, and all of them are done. "Left" counts what
has no equivalent here yet. Only projects under the plain MIT License are ported, and
each group's files end with the notice of their project.

| Registry | Total | Done | Left |
|---|---|---|---|
| Evil Charts | 15 | 15 | 0 |
| Cult UI | 154 | 154 | 0 |
| Motion Primitives | 33 | 33 | 0 |
| Kibo UI | 40 | 39 | 0 |
| Fancy Components | 45 | 45 | 0 |
| Prompt Kit | 23 | 22 | 0 |
| Kokonut UI | 143 | 143 | 0 |
| Chanhdai (ncdai) | 68 | 66 | 0 |
| ElevenLabs UI | 28 | 28 | 0 |
| Bklit UI | 62 | 62 | 0 |
| Dice UI | 53 | 53 | 0 |
| Wigggle UI | 109 | 109 | 0 |
| assistant-ui | 151 | 125 | 0 |

Kibo's sandbox and Prompt Kit's JSX preview are not possible: they run
JavaScript. Chanhdai's Carbon ads and Twemoji load a script and pictures from
the web. ElevenLabs' conversation is `promptkit/chat_container` here, and
Dice's mask input is `input_mask`. Of Chanhdai's, text-swap is
`motionprimitives/text_loop`, scroll-fade-effect is `diceui/scroller`,
toc-minimap is `fluid/table_of_contents`, logos-carousel and social-proof-01 are
`cult/logo_carousel`, social-proof-02 is `ncdai/swap_grid`,
testimonials-marquee is `magicui/marquee` with testimonials, share-menu is
`menu`, brand-assets-menu is `context_menu`, not-found-01 is `empty` (without
its game), and typography is `typography`.

Bklit draws what a chart says beside its values as parts to put into a chart.
Here band, callout, chart-callout, deadline, markers, projection-line,
reference-area, trend-line and weekends are the notes of one component,
`bklit/annotated_chart`; background and patterns are `bklit/pattern`, gradients
are `evilcharts/texture`, choropleth-chart and globe-chart are
`bklit/region_map`, bar-depth is `bklit/glass_bars`, ring-chart and
particle-reveal are `bklit/particle_rings`, shader-reveal is
`bklit/light_reveal`, the stat cards are `bklit/stat_flow` and `bklit/map_stat`,
and both dashboards are examples of `bklit/dashboard`.

Of Cult's, canvas-fractal-grid and bg-animated-fractal-dot-grid are both
`cult/dot_field`, gradient-button-group is `cult/ring_nav`, tabs-illustration is
`cult/illustrated_tabs` with `cult/light_grid`, and apple-pro-display-xdr is
`cult/display` with a dock on its screen. Fancy's cursor-attractor-and-gravity
is `fancy/gravity`. Kokonut's ai-3d-model is `kokonutui/model_studio`,
drape-background is `kokonutui/curtain`, and rain-glass-background is
`kokonutui/rain_window`.

Most of Wigggle's 109 entries are the same widget in another style, so they are
one component here with the options that differ:

| Entries | Components in `wigggle` |
|---|---|
| calendar | `month`, `agenda`, `up_next`, `day_strip`, `day_plan`, `event` |
| clock | `clock`, `digital_clock`, `world_clocks`, `alarms`, `timer` |
| dashboard | `visitors`, `site_stats`, `deployment`, `facts`, `quick_task`, `spark` |
| finance, stocks | `net_worth`, `spending`, `bills`, `ring`, `stock`, `watchlist`, `portfolio` |
| media | `now_playing`, `cover_player`, `playlist`, `albums`, `control_wheel`, `direction_pad` |
| productivity | `todo`, `streaks`, `habit`, `goals`, `quick_task`, `timer`, `app_usage` |
| sale | `coupon`, `scratch_card`, `email_offer`, `shipping` |
| sports | `score`, `fixtures`, `box_score`, `innings` |
| weather | `weather`, `forecast`, `sky` |

Many of assistant-ui's entries do the same as components that were here before,
and others only carry code for React. What it adds is in `assistantui`; the
rest is:

| Entries | Components |
|---|---|
| loading-state, thinking-indicator, typing-indicator, image-generation | `promptkit/loader`, `promptkit/thinking_bar`, `elevenlabs/matrix` |
| reasoning, reasoning-panel, run-activity, tool-timeline, web-search | `promptkit/reasoning`, `promptkit/chain_of_thought`, `promptkit/steps` |
| tool-call, tool-group, tool-fallback, tool-error | `promptkit/tool`, `kokonutui/tool_calls`, `kokonutui/stack_trace` |
| streaming-text, markdown-text, syntax-highlighter, shiki-highlighter | `promptkit/response_stream`, `promptkit/markdown`, `code_block` |
| message-pair, message-actions, message-branches, edit-message, speaker-identity, day-separator | `message`, `promptkit/feedback_bar`, `kokonutui/branches`, `kokonutui/inline_edit`, `marker` |
| thread, chat-panel, scroll-anchor, shared-conversation, empty-state | `promptkit/chat_container`, `message_scroller`, `elevenlabs/transcript_viewer`, `empty` |
| composer, mobile-composer, suggestions, message-queue, attachment, file, image | `promptkit/prompt_input`, `promptkit/prompt_suggestion`, `kokonutui/message_queue`, `attachment` |
| composer-trigger-popover, directive-text, quote, quote-reply | `diceui/mention`, `diceui/selection_toolbar` |
| approval-card, option-list, question-flow, recommendation-card, elicitation-form | `toolui/approval_card`, `toolui/option_list`, `toolui/question_flow`, `questionnaire` |
| sources, inline-citation, link-preview, image-gallery, code-diff, diff-viewer, reviewable-diff | `toolui/citation`, `toolui/link_preview`, `toolui/image_gallery`, `toolui/code_diff`, `kokonutui/diff_review` |
| agent-plan, todo-list, subagent-list, agent-status, task-card, agent-handoff, job-progress | `toolui/plan`, `kokonutui/agent_lanes`, `kokonutui/status_island`, `toolui/task_state`, `kokonutui/handoff`, `toolui/progress_tracker` |
| model-picker, model-selector, regenerate-menu, context-display, context-breakdown, settings-panel | `kokonutui/model_selector`, `menu`, `kokonutui/context_meter`, `toolui/preferences_panel` |
| checkpoint-history, memory-chips, prompt-library, onboarding, feedback-dialog | `kokonutui/checkpoint`, `kokonutui/memory`, `cult/prompt_library`, `cult/onboarding`, `dialog` |
| data-table, chart, spec-sheet, timeline, activity-graph, heat-graph, number-ticker, dot-matrix | `data_table`, `chart`, `toolui/panel`, `diceui/timeline`, `kibo/contribution_graph`, `magicui/number_ticker`, `elevenlabs/matrix` |
| terminal-block, code-runner, file-tree, diagram, mermaid-diagram, flow-graph, artifact-card, canvas-split | `terminal`, `kokonutui/code_run`, `file_tree`, `flow_chart`, `image_zoom`, `resizable` |
| media-player, voice, voice-conversation, map-answer, geo-map | `video_player`, `toolui/audio_player`, `elevenlabs/voice_call`, `kokonutui/location_picker` |
| command-palette, thread-search, sidebars, badge, tabs, accordion, select, tooltip-icon-button | the component of that name, `command` and `sidebar` |

Twenty-six of its entries have nothing to draw, and are left out: helpers and
styles that the others share (such as elements-surfaces, elements-tokens and
use-copy-to-clipboard), starting points for servers (ai-sdk, eve), and the
runtime of generative-ui.

## Where they do less than the originals

- **Editors**: Kibo's and Dice's are both `kibo/editor`. It edits Markdown, with
  buttons, commands and shortcuts, and shows how it reads. The originals format
  the text while it is typed, and also change tables cell by cell.
- **Presentation**: `diceui/presentation` moves, resizes, edits and removes what
  is on slides that the app describes. The original also opens and saves
  PowerPoint files, and turns things around.

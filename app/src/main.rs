//! Solid: the application window.
//!
//! One window: a toolbar, the object list on the left, the 3D view in the middle, the properties
//! panel on the right and a status bar. The document (`solid-model`) is the single source of
//! truth. Every command changes the document and then calls [`App::document_changed`], which
//! sends the root solids to the modeling worker (`solid-engine`), gives the view the bodies and
//! refreshes the panels. Sketch solves run here. Body evaluation runs on the worker.

pub use makepad_widgets;

mod close_prompt;
mod combine;
mod field_choices;
mod history;
mod dimensions;
mod disk;
mod recent;
mod recovery;
mod working_files;
mod export;
mod import;
mod features;
mod part_sketch;
mod extrusion_ends;
mod field_number;
use field_number::{Quantity, read_value};
mod finish;
use finish::Finish;
mod inspect_view;
mod mass_properties;
mod measurement;
use measurement::Tool;
mod object_list;
mod tree_menu;
mod feature_dimensions;
mod parts;
mod patterns;
mod planes;
use parts::PickedPart;
mod replacement;
mod rotate;
mod sections;
mod sketch_tools;
mod sketch_ui;
mod sketch_timing;
mod sketch_copies;
mod sketch_trim;
mod worker_failures;
use features::{Editor, Feature, SketchCommand};
use sketch_tools::{Drawing, Effect, SketchTool};

use makepad_widgets::makepad_platform::event::finger::TouchState;
use makepad_widgets::makepad_platform::thread::SignalToUI;
use makepad_widgets::*;
use object_list::ObjectListWidgetRefExt;
use solid_engine::{DisplayWorker, Mesh, MeshEngine, Plane, Worker};
#[cfg(test)]
use solid_model::Shape;
use solid_model::{CombineMode, Document, ItemId, ShapeKind, WriteMode};
use solid_viewport::{MeshData, SceneBody, SolidViewportWidgetRefExt, StandardView, ViewportAction};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    let Bar = SolidView{
        width: Fill height: Fit
        flow: Right spacing: 4
        align: Align{y: 0.5}
        padding: Inset{left: 8 right: 8 top: 6 bottom: 6}
        draw_bg.color: #xeef0f4
    }
    // Two command rows below the first are visible in either modeling or sketch mode.
    let Toolbar = Bar{
        height: 40 spacing: 2
        padding: Inset{left: 8 right: 8 top: 2 bottom: 2}
    }
    let Sep = SolidView{
        width: 1 height: 20
        margin: Inset{left: 4 right: 4 top: 0 bottom: 0}
        draw_bg.color: #xc9d0da
    }
    let Line = SolidView{width: Fill height: 1 draw_bg.color: #xd0d6de}
    let VLine = SolidView{width: 1 height: Fill draw_bg.color: #xd0d6de}
    let Heading = Label{
        margin: Inset{left: 0 right: 0 top: 8 bottom: 0}
        draw_text.color: #x1f2937
        draw_text.text_style: theme.font_bold{}
    }
    let Caption = Label{width: 62 draw_text.color: #x4b5563}
    let PropertyNote = Label{width: Fill text: "" draw_text.color: #x6b7280}
    let Field = TextInput{width: Fill height: Fit empty_text: ""}
    let Row = View{
        width: Fill height: Fit
        flow: Right spacing: 6
        align: Align{y: 0.5}
    }
    let Swatch = Button{width: 22 height: 22 text: ""}
    // The arrow beside a field whose value is one of a few words (N-077).
    let ChoiceButton = ButtonOutline{
        visible: false width: 25 height: 22 padding: 0 text: "▾"
        draw_text +: {
            color: #x334763 color_hover: #x334763 color_down: #x334763 color_focus: #x334763
            text_style +: {font_size: 12}
        }
    }
    let ToolbarButton = Button{
        height: 34
        flow: Down
        spacing: 1
        padding: Inset{left: 3 right: 3 top: 2 bottom: 2}
        margin: Inset{}
        icon_walk: Walk{width: 16 height: 16}
        draw_icon.color: #x334763
        draw_text.text_style.font_size: 9.5
        draw_bg +: {
            color_hover: #xdce6f2
            color_down: #xa9c0dd
        }
    }
    let FileButton = ToolbarButton{padding: Inset{left: 1 right: 1 top: 2 bottom: 2}}
    let TopButton = ToolbarButton{padding: Inset{left: 2 right: 2 top: 2 bottom: 2}}
    let FileSep = Sep{margin: Inset{left: 1 right: 1}}
    let ModeButton = ToolbarButton{
        animator +: {
            open: {
                default: @off
                off: AnimatorState{
                    apply: {
                        draw_bg: {
                            color: theme.color_outset
                            color_hover: #xdce6f2
                            color_focus: theme.color_outset_focus
                            border_color: theme.color_bevel
                        }
                    }
                }
                on: AnimatorState{
                    apply: {
                        draw_bg: {color: #xbcd4f3 color_hover: #xb4cef0 color_focus: #xbcd4f3 border_color: #x88a8cf}
                    }
                }
            }
        }
    }

    let TopModeButton = ModeButton{padding: Inset{left: 2 right: 2 top: 2 bottom: 2}}

    startup() do #(App::script_component(vm)){
        constraint_row: ButtonFlatter{width: Fill height: Fit align: Align{x: 0.0 y: 0.5}}
        ui: Root{
            main_window := Window{
                window.inner_size: vec2(1320, 820)
                window.title: "Solid"
                pass.clear_color: #xeef0f4
                body +: {
                    flow: Down
                    Toolbar{
                        spacing: 0
                        padding: Inset{left: 4 right: 4 top: 2 bottom: 2}
                        new_doc := FileButton{text: "New" draw_icon.svg: crate_resource("self:resources/icons/file.new.svg")}
                        open_doc := FileButton{text: "Open" draw_icon.svg: crate_resource("self:resources/icons/file.open.svg")}
                        recent_doc := FileButton{text: "Recent" draw_icon.svg: crate_resource("self:resources/icons/file.recent.svg")}
                        import_step := FileButton{text: "Import STEP" draw_icon.svg: crate_resource("self:resources/icons/file.import_step.svg")}
                        save_doc := FileButton{text: "Save" draw_icon.svg: crate_resource("self:resources/icons/file.save.svg")}
                        save_as := FileButton{text: "Save As" draw_icon.svg: crate_resource("self:resources/icons/file.save_as.svg")}
                        export_stl := FileButton{text: "Export STL" draw_icon.svg: crate_resource("self:resources/icons/file.export_stl.svg")}
                        export_step := FileButton{text: "Export STEP" draw_icon.svg: crate_resource("self:resources/icons/file.export_step.svg")}
                        FileSep{}
                        undo := TopButton{text: "Undo" draw_icon.svg: crate_resource("self:resources/icons/edit.undo.svg")}
                        redo := TopButton{text: "Redo" draw_icon.svg: crate_resource("self:resources/icons/edit.redo.svg")}
                        FileSep{}
                        tool_select := TopModeButton{text: "Select" draw_icon.svg: crate_resource("self:resources/icons/tool.select.svg")}
                        tool_move := TopModeButton{text: "Move" draw_icon.svg: crate_resource("self:resources/icons/tool.move.svg")}
                        tool_rotate := TopModeButton{text: "Rotate" draw_icon.svg: crate_resource("self:resources/icons/tool.rotate.svg")}
                        tool_measure := TopModeButton{text: "Measure" draw_icon.svg: crate_resource("self:resources/icons/tool.measure.svg")}
                        FileSep{}
                        duplicate := TopButton{text: "Duplicate" draw_icon.svg: crate_resource("self:resources/icons/edit.duplicate.svg")}
                        delete := TopButton{text: "Delete" draw_icon.svg: crate_resource("self:resources/icons/edit.delete.svg")}
                        Filler{}
                        view_fit := TopButton{text: "Fit" draw_icon.svg: crate_resource("self:resources/icons/view.fit.svg")}
                        view_front := TopButton{text: "Front" draw_icon.svg: crate_resource("self:resources/icons/view.standard.front.svg")}
                        view_back := TopButton{text: "Back" draw_icon.svg: crate_resource("self:resources/icons/view.standard.back.svg")}
                        view_top := TopButton{text: "Top" draw_icon.svg: crate_resource("self:resources/icons/view.standard.top.svg")}
                        view_bottom := TopButton{text: "Bottom" draw_icon.svg: crate_resource("self:resources/icons/view.standard.bottom.svg")}
                        view_right := TopButton{text: "Right" draw_icon.svg: crate_resource("self:resources/icons/view.standard.right.svg")}
                        view_left := TopButton{text: "Left" draw_icon.svg: crate_resource("self:resources/icons/view.standard.left.svg")}
                        view_iso := TopButton{text: "Iso" draw_icon.svg: crate_resource("self:resources/icons/view.standard.isometric.svg")}
                        perspective := TopModeButton{text: "Perspective" draw_icon.svg: crate_resource("self:resources/icons/view.perspective.svg")}
                        section_toggle := TopModeButton{text: "Section" draw_icon.svg: crate_resource("self:resources/icons/view.section.svg")}
                        display_shaded_edges := TopModeButton{text: "Shaded Edges" draw_icon.svg: crate_resource("self:resources/icons/view.mode.shaded_edges.svg")}
                        display_shaded := TopModeButton{text: "Shaded" draw_icon.svg: crate_resource("self:resources/icons/view.mode.shaded.svg")}
                        display_wireframe := TopModeButton{text: "Wireframe" draw_icon.svg: crate_resource("self:resources/icons/view.mode.wireframe.svg")}
                    }
                    recent_files := View{visible: false width: Fill height: Fit flow: Down}
                    recovery_offer := Bar{visible: false
                        recovery_text := Label{width: Fill draw_text.color: #x334763}
                        recover_open := Button{text: "Open Recovered"}
                        recover_discard := Button{text: "Discard"}
                    }
                    feature_bar := Toolbar{
                        add_box := ToolbarButton{text: "Box" draw_icon.svg: crate_resource("self:resources/icons/primitive.box.svg")}
                        add_cylinder := ToolbarButton{text: "Cylinder" draw_icon.svg: crate_resource("self:resources/icons/primitive.cylinder.svg")}
                        add_sphere := ToolbarButton{text: "Sphere" draw_icon.svg: crate_resource("self:resources/icons/primitive.sphere.svg")}
                        add_cone := ToolbarButton{text: "Cone" draw_icon.svg: crate_resource("self:resources/icons/primitive.cone.svg")}
                        add_torus := ToolbarButton{text: "Torus" draw_icon.svg: crate_resource("self:resources/icons/primitive.torus.svg")}
                        Sep{}
                        sketch_front := ToolbarButton{text: "Sketch Front" draw_icon.svg: crate_resource("self:resources/icons/sketch.front.svg")}
                        sketch_top := ToolbarButton{text: "Sketch Top" draw_icon.svg: crate_resource("self:resources/icons/sketch.top.svg")}
                        sketch_right := ToolbarButton{text: "Sketch Right" draw_icon.svg: crate_resource("self:resources/icons/sketch.right.svg")}
                        sketch_on_face := ToolbarButton{text: "Sketch on Face" draw_icon.svg: crate_resource("self:resources/icons/sketch.on_face.svg")}
                        edit_sketch := ToolbarButton{text: "Edit Sketch" draw_icon.svg: crate_resource("self:resources/icons/sketch.new.svg")}
                        rib := ToolbarButton{text: "Rib" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                    }
                    operation_bar := Toolbar{
                        extrude := ToolbarButton{text: "Extrude" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                        extrude_cut := ToolbarButton{text: "Extrude Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude_cut.svg")}
                        revolve := ToolbarButton{text: "Revolve" draw_icon.svg: crate_resource("self:resources/icons/feature.revolve.svg")}
                        sweep := ToolbarButton{text: "Sweep" draw_icon.svg: crate_resource("self:resources/icons/feature.sweep.svg")}
                        loft := ToolbarButton{text: "Loft" draw_icon.svg: crate_resource("self:resources/icons/feature.loft.svg")}
                        Sep{}
                        fillet := ToolbarButton{text: "Fillet" draw_icon.svg: crate_resource("self:resources/icons/feature.fillet.svg")}
                        chamfer := ToolbarButton{text: "Chamfer" draw_icon.svg: crate_resource("self:resources/icons/feature.chamfer.svg")}
                        shell := ToolbarButton{text: "Shell" draw_icon.svg: crate_resource("self:resources/icons/feature.shell.svg")}
                        hole := ToolbarButton{text: "Hole" draw_icon.svg: crate_resource("self:resources/icons/feature.hole.svg")}
                        linear_pattern := ToolbarButton{text: "Linear Pattern" draw_icon.svg: crate_resource("self:resources/icons/feature.linear_pattern.svg")}
                        circular_pattern := ToolbarButton{text: "Circular Pattern" draw_icon.svg: crate_resource("self:resources/icons/feature.circular_pattern.svg")}
                        mirror := ToolbarButton{text: "Mirror" draw_icon.svg: crate_resource("self:resources/icons/feature.mirror.svg")}
                        Sep{}
                        combine_union := ToolbarButton{text: "Union" draw_icon.svg: crate_resource("self:resources/icons/feature.union.svg")}
                        combine_cut := ToolbarButton{text: "Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.cut.svg")}
                        combine_intersect := ToolbarButton{text: "Intersect" draw_icon.svg: crate_resource("self:resources/icons/feature.intersect.svg")}
                        add_plane := ToolbarButton{text: "Plane" draw_icon.svg: crate_resource("self:resources/icons/feature.plane.svg")}
                    }
                    sketch_bar := Toolbar{
                        visible: false
                        sketch_line := ModeButton{text: "Line" draw_icon.svg: crate_resource("self:resources/icons/sketch.line.svg")}
                        sketch_rectangle := ModeButton{text: "Rectangle" draw_icon.svg: crate_resource("self:resources/icons/sketch.rectangle.svg")}
                        sketch_circle := ModeButton{text: "Circle" draw_icon.svg: crate_resource("self:resources/icons/sketch.circle.svg")}
                        sketch_arc := ModeButton{text: "Arc" draw_icon.svg: crate_resource("self:resources/icons/sketch.arc.svg")}
                        sketch_centreline := ModeButton{text: "Centreline" draw_icon.svg: crate_resource("self:resources/icons/sketch.construction.svg")}
                        sketch_slot := ModeButton{text: "Slot" draw_icon.svg: crate_resource("self:resources/icons/sketch.slot.svg")}
                        sketch_path := ModeButton{text: "Path" draw_icon.svg: crate_resource("self:resources/icons/sketch.chain.svg")}
                        sketch_pick := ModeButton{text: "Pick" draw_icon.svg: crate_resource("self:resources/icons/sketch.pick.svg")}
                        sketch_size_label := Label{text: "Size"}
                        sketch_size := TextInput{width: 110 empty_text: "40 20 or 12.5"}
                        finish_sketch := ToolbarButton{text: "Finish Sketch" draw_icon.svg: crate_resource("self:resources/icons/tool.accept.svg")}
                        sketch_marks := CheckBox{text: "Marks"}
                        sketch_trim := ModeButton{text: "Trim" draw_icon.svg: crate_resource("self:resources/icons/feature.cut.svg")}
                        sketch_centre_rect := ModeButton{text: "Centre Rectangle" draw_icon.svg: crate_resource("self:resources/icons/sketch.rectangle.svg")}
                        part_ready := Label{visible: false text: ""}
                    }
                    relation_bar := Toolbar{
                        visible: false
                        sketch_horizontal := ToolbarButton{text: "Horizontal" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.horizontal.svg")}
                        sketch_vertical := ToolbarButton{text: "Vertical" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.vertical.svg")}
                        sketch_coincident := ToolbarButton{text: "Coincident" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.coincident.svg")}
                        sketch_parallel := ToolbarButton{text: "Parallel" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.parallel.svg")}
                        sketch_perpendicular := ToolbarButton{text: "Perpendicular" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.perpendicular.svg")}
                        sketch_tangent := ToolbarButton{text: "Tangent" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.tangent.svg")}
                        sketch_equal := ToolbarButton{text: "Equal" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.equal.svg")}
                        sketch_fix := ToolbarButton{text: "Fix" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.fix.svg")}
                        sketch_dimension := ToolbarButton{text: "Dimension" draw_icon.svg: crate_resource("self:resources/icons/sketch.dimension.svg")}
                        sketch_fillet := ToolbarButton{text: "Sketch Fillet" draw_icon.svg: crate_resource("self:resources/icons/sketch.fillet.svg")}
                        sketch_midpoint := ToolbarButton{text: "Midpoint" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.coincident.svg")}
                        sketch_ring := ToolbarButton{text: "Sketch Ring" draw_icon.svg: crate_resource("self:resources/icons/feature.circular_pattern.svg")}
                        sketch_row := ToolbarButton{text: "Sketch Row" draw_icon.svg: crate_resource("self:resources/icons/feature.linear_pattern.svg")}
                        sketch_offset := ToolbarButton{text: "Offset" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.parallel.svg")}
                        sketch_mirror := ToolbarButton{text: "Sketch Mirror" draw_icon.svg: crate_resource("self:resources/icons/feature.mirror.svg")}
                        part_sketch_bar := View{
                            visible: false width: Fit height: Fit flow: Right spacing: 3
                            convert := ToolbarButton{text: "Convert" draw_icon.svg: crate_resource("self:resources/icons/sketch.convert.svg")}
                            replace_edge := ToolbarButton{text: "Replace Reference" draw_icon.svg: crate_resource("self:resources/icons/sketch.reference.replace.svg")}
                            release_edge := ToolbarButton{text: "Release Reference" draw_icon.svg: crate_resource("self:resources/icons/sketch.reference.release.svg")}
                        }
                    }
                    section_bar := Toolbar{
                        visible: false
                        spacing: 6
                        Label{text: "Section Plane"}
                        section_plane := TextInput{width: 55 empty_text: ""}
                        choose_section_plane := ChoiceButton{visible: true width: 23 a11y_name: "Choose section plane"}
                        Label{text: "Section Offset"}
                        section_offset := TextInput{width: 90 empty_text: ""}
                        Label{text: "mm"}
                        section_flip := CheckBox{text: "Flip"}
                        section_on_face := ModeButton{text: "On Face" draw_icon.svg: crate_resource("self:resources/icons/view.section_on_face.svg")}
                    }
                    mirror_choice := Bar{visible: false
                        Label{text: "Mirror plane"}
                        choose_mirror_plane := ButtonOutline{text: "Plane ▾" a11y_name: "Choose mirror plane"}
                        mirror_front := Button{text: "Front plane"}
                        mirror_top := Button{text: "Top plane"}
                        mirror_right := Button{text: "Right plane"}
                        cancel_mirror := Button{text: "Cancel Mirror"}
                    }
                    Line{}
                    View{
                        width: Fill height: Fill
                        flow: Right
                        SolidView{
                            width: 230 height: Fill
                            flow: Down
                            draw_bg.color: #xf8f9fb
                            View{
                                width: Fill height: Fit
                                padding: Inset{left: 10 right: 10 top: 0 bottom: 6}
                                Heading{text: "Objects"}
                            }
                            object_list := mod.widgets.ObjectList{}
                            View{width: Fill height: Fit flow: Right spacing: 4 padding: 4
                                roll_back := Button{text: "Roll Back"}
                                roll_forward := Button{text: "Roll Forward" visible: false}
                            }
                        }
                        VLine{}
                        viewport := mod.widgets.SolidViewport{}
                        VLine{}
                        property_scroll := SolidView{
                            scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true scroll_bar_y.drag_scrolling: true scroll_bar_y.auto_hide: false scroll_bar_y.draw_bg.color: #xb9bec6 scroll_bar_y.draw_bg.color_hover: #x9aa1ab scroll_bar_y.draw_bg.color_drag: #x8a919b}
                            width: 250 height: Fill
                            flow: Down spacing: 6
                            padding: Inset{left: 10 right: 10 top: 0 bottom: 10}
                            draw_bg.color: #xf8f9fb
                            Heading{text: "Properties"}
                            sketch_pattern_fields := View{
                                visible: false width: Fill height: Fit flow: Down spacing: 4
                                copy_heading := Heading{text: "Sketch Row"}
                                copy_help := PropertyNote{}
                                Row{copy_count_label := Caption{text: "Count"} copy_count := Field{}}
                                copy_row_fields := View{width: Fill height: Fit flow: Down spacing: 4
                                    Row{copy_spacing_label := Caption{text: "Spacing"} copy_spacing := Field{}}
                                    Row{copy_direction_label := Caption{text: "Direction"} copy_direction := Field{empty_text: "X, Y or Line"} choose_copy_direction := ChoiceButton{visible: true a11y_name: "Choose direction"}}
                                }
                                Row{copy_apply := Button{text: "Apply Row"} copy_cancel := Button{text: "Cancel"}}
                            }
                            sketch_state := Label{visible: false width: Fill}
                            sketch_picks := Label{visible: false width: Fill}
                            note_row := View{
                                width: Fill height: 42
                                selection_note := Label{width: Fill text: "Nothing selected" draw_text.color: #x6b7280}
                            }
                            props := View{
                                width: Fill height: Fit
                                flow: Down spacing: 4
                                Row{Caption{text: "Name"} name := Field{}}
                                driving_row := Row{visible: false driving_caption := Caption{text: "Value"} driving_value := Field{}}
                                size_heading := Heading{width: Fill text: "Size (mm)"}
                                param0_row := Row{param0_label := Caption{text: ""} param0 := Field{} choice0 := ChoiceButton{a11y_name: "Choose value"}}
                                param1_row := Row{param1_label := Caption{text: ""} param1 := Field{} choice1 := ChoiceButton{a11y_name: "Choose axis"}}
                                param2_row := Row{height: 28 param2_label := Caption{text: ""} param2 := Field{}}
                                param3_row := Row{height: 28 visible: false param3_label := Caption{text: ""} param3 := Field{}}
                                param4_row := Row{visible: false param4_label := Caption{text: ""} param4 := Field{} choice4 := ChoiceButton{a11y_name: "Choose hole kind"}}
                                param5_row := Row{visible: false param5_label := Caption{text: ""} param5 := Field{} choice5 := ChoiceButton{a11y_name: "Choose screw size"}}
                                param6_row := Row{visible: false param6_label := Caption{text: ""} param6 := Field{}}
                                param7_row := Row{visible: false param7_label := Caption{text: ""} param7 := Field{}}
                                constraint_rows := View{visible: false width: Fill height: Fit flow: Down}
                                separate_body := CheckBox{visible: false text: "Separate body"}
                                both_sides := CheckBox{visible: false text: "Both sides"}
                                reverse_direction := CheckBox{visible: false text: "Reverse Direction"}
                                centre_slot := View{visible: false width: Fill height: 28 flow: Right spacing: 3
                                    from_edges := ButtonOutline{text:"From two edges"}
                                    centre_hole := ButtonOutline{
                                        visible: false text: "Centre"
                                        draw_bg +: {border_color: #x687b93 border_color_hover: #x425e80 border_color_down: #x334c68}
                                        draw_text +: {color: #x29415d color_hover: #x20344c color_down: #x17293c}
                                    }
                                }
                                rib_flip := CheckBox{visible: false text: "Flip rib side"}
                                whole_body := CheckBox{visible: false text: "Whole body"}
                                keep_original := CheckBox{visible: false text: "Keep Original"}
                                suppressed := CheckBox{visible: false text: "Suppressed"}
                                use_pick := Button{visible: false text: "Use Pick"}
                                remove_feature := Button{visible: false text: "Remove Feature"}
                                readouts := View{
                                    width: Fill height: 132 flow: Down
                                    padding: Inset{right: 10}
                                    size_note_slot := View{width: Fill height: 42
                                        scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                        measure := PropertyNote{}
                                    }
                                    body_mass := Label{width: Fill height: 20 draw_text.color: #x6b7280}
                                    mass_note_slot := View{width: Fill height: 42
                                        scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                        mass_note := PropertyNote{visible: false}
                                    }
                                    View{width: Fill height: Fill
                                        scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                        build_state := PropertyNote{}
                                    }
                                }
                                position_heading := Heading{width: Fill text: "Position (mm)"}
                                Row{Caption{text: "X"} pos_x := Field{}}
                                Row{Caption{text: "Y"} pos_y := Field{}}
                                Row{Caption{text: "Z"} pos_z := Field{}}
                                Heading{text: "Rotation (degrees)"}
                                Row{Caption{text: "X"} rot_x := Field{}}
                                Row{Caption{text: "Y"} rot_y := Field{}}
                                Row{Caption{text: "Z"} rot_z := Field{}}
                                density_row := Row{Label{text: "Density (g/cm³)"} density := Field{}}
                                density_source := PropertyNote{visible: false}
                                colour_heading := Heading{text: "Colour"}
                                colour_row := Row{
                                    spacing: 5
                                    color0 := Swatch{draw_bg +: {color: #xa8b2c0 color_hover: #xa8b2c0 color_down: #xa8b2c0 color_focus: #xa8b2c0}}
                                    color1 := Swatch{draw_bg +: {color: #xc4aa78 color_hover: #xc4aa78 color_down: #xc4aa78 color_focus: #xc4aa78}}
                                    color2 := Swatch{draw_bg +: {color: #x8cb496 color_hover: #x8cb496 color_down: #x8cb496 color_focus: #x8cb496}}
                                    color3 := Swatch{draw_bg +: {color: #xbe8c8c color_hover: #xbe8c8c color_down: #xbe8c8c color_focus: #xbe8c8c}}
                                    color4 := Swatch{draw_bg +: {color: #x96a0c8 color_hover: #x96a0c8 color_down: #x96a0c8 color_focus: #x96a0c8}}
                                    color5 := Swatch{draw_bg +: {color: #xd9c36a color_hover: #xd9c36a color_down: #xd9c36a color_focus: #xd9c36a}}
                                    color6 := Swatch{draw_bg +: {color: #x6fa8c9 color_hover: #x6fa8c9 color_down: #x6fa8c9 color_focus: #x6fa8c9}}
                                    color7 := Swatch{draw_bg +: {color: #xd98a5b color_hover: #xd98a5b color_down: #xd98a5b color_focus: #xd98a5b}}
                                }
                            }
                        }
                    }
                    Line{}
                    save_conflict := Bar{visible: false
                        overwrite_file := Button{text: "Overwrite"}
                        conflict_save_as := Button{text: "Save Under Another Name"}
                        reload_file := Button{text: "Reload"}
                        cancel_conflict := Button{text: "Cancel"}
                    }
                    copy_destination := Bar{visible: false
                        Label{text: "New filename"}
                        conflict_name := Field{}
                        save_copy := Button{text: "Save Copy"}
                    }
                    close_prompt := Bar{visible: false
                        Label{text: "Save changes before closing?"}
                        close_save := Button{text: "Save"}
                        close_discard := Button{text: "Do Not Save"}
                        close_cancel := Button{text: "Cancel"}
                    }
                    rollback_status := Label{visible: false draw_text.color: #x754715}
                    Bar{
                        status := Label{text: "Ready" draw_text.color: #x4b5563}
                        open_conflict := Row{visible: false width: Fit
                            open_conflict_text := Label{text: "" draw_text.color: #x4b5563}
                            open_anyway := Button{text: "Open Anyway"}
                            cancel_open := Button{text: "Cancel"}
                        }
                        sketch_status := Label{visible: false draw_text.color: #x4b5563}
                        Filler{}
                        hint := Label{text: "Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm" draw_text.color: #x6b7280}
                    }
                    tree_menu := TreeMenu{}
                }
            }
        }
    }
}

/// The colours of the properties panel's swatches, in order.
const SWATCHES: [[u8; 3]; 8] = [
    [0xa8, 0xb2, 0xc0],
    [0xc4, 0xaa, 0x78],
    [0x8c, 0xb4, 0x96],
    [0xbe, 0x8c, 0x8c],
    [0x96, 0xa0, 0xc8],
    [0xd9, 0xc3, 0x6a],
    [0x6f, 0xa8, 0xc9],
    [0xd9, 0x8a, 0x5b],
];

/// A built body: the engine's mesh, and the same triangles in the view's form.
struct BuiltBody {
    /// A preview can stay visible during a rebuild. Picking and export require the current mesh.
    current: bool,
    mesh: Arc<Mesh>,
    view: Arc<MeshData>,
}

/// An item's placement when a handle drag began.
struct DragStart {
    id: ItemId,
    position: [f64; 3],
    rotation: [f64; 3],
}

/// A file dialog that is open, and what its answer is for.
enum Asked {
    Open(u64),
    Import(u64),
    OpenSelected(PathBuf),
    Save,
    Export(u64, export::EncodedExport),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Discard { New, Open, Import, Reload, Close, Quit, Recent(usize), Recover, Backup }

/// A quit asked for while a file is being written (N-078).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Closing {
    #[default]
    No,
    /// Close when the write is confirmed.
    AfterSave(Discard),
    /// The person asked again: end now, without waiting, keeping the recovery copy.
    Now,
}

/// User intent at the boundary shared by raw input, semantic actions and commands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Interaction { Request(Discard), Canvas, FaceButton, Command, Escape, Key }

impl From<Command> for Interaction {
    fn from(command: Command) -> Self {
        if let Command::Discard(kind) = command { Self::Request(kind) } else { Self::Command }
    }
}

fn may_discard(pending: &mut Option<Discard>, command: Option<Discard>, modified: bool) -> bool {
    let previous = pending.take();
    if command.is_none() || previous == command || !modified {
        return true;
    }
    *pending = command;
    false
}

#[derive(Clone, Copy, Debug)]
enum Command {
    Discard(Discard),
    Save,
    SaveAs,
    ExportStl,
    ExportStep,
    Undo,
    Redo,
    Add(ShapeKind),
    Combine(CombineMode),
    Finish(Finish),
    Pattern(patterns::PatternTool),
    Suppress(bool),
    RemoveFeature,
    RollBack,
    RollForward,
    UsePick,
    Tool(Tool),
    Sketch(SketchCommand),
    Duplicate,
    Delete,
    DeletePart,
    SelectAll,
    Visibility(ItemId, bool),
    Colour(ItemId, [u8; 3]),
    Pick(Option<ItemId>, bool),
    PickHeading(ItemId, bool),
    Part(Option<PickedPart>, bool),
    Section,
    Plane,
    Display(solid_viewport::Display),
    Fit,
    View(StandardView),
    Perspective,
}

enum FileResult {
    Imported(Document, Vec<String>),
    Opened(Document, solid_model::FileVersion, Option<Arc<disk::OpenDocument>>),
    Elsewhere(Elsewhere),
    SaveConflict(String, Result<disk::Observed, String>),
    Saved(u64, Option<String>, solid_model::FileVersion, Option<Arc<disk::OpenDocument>>),
    Recovered(Document, Option<solid_model::FileVersion>, Option<Arc<disk::OpenDocument>>, recovery::Record, Option<PathBuf>),
    Exported(String),
    ExportDestination(solid_model::CheckedOutput, export::Format),
    NewPath(Option<PathBuf>),
}

enum Elsewhere {
    Open(PathBuf),
    SaveAs(WriteMode, disk::Observed),
}

use disk::SaveRequest;

struct PendingFile {
    operation: FileOperation,
    path: PathBuf,
    receive: solid_worker::Reply<Result<FileResult, String>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FileOperation { Save, Open, Import }

impl FileOperation {
    fn message(self) -> &'static str {
        match self { Self::Save => "Saving ...", Self::Open => "Opening ...", Self::Import => "Importing STEP ..." }
    }
}

struct State {
    doc: Document,
    path: Option<PathBuf>,
    initial_link_target: Option<PathBuf>,
    save_conflict: Option<(PathBuf, Result<disk::Observed, String>)>,
    disk_version: Option<solid_model::FileVersion>,
    open_document: Option<Arc<disk::OpenDocument>>,
    lease_warning_shown: bool,
    open_elsewhere: Option<(PathBuf, Elsewhere)>,
    selection: Vec<ItemId>,
    headings: std::collections::HashSet<ItemId>,
    lit_feature: Option<ItemId>,
    last_combination_notices: HashMap<ItemId, (u64, String)>,
    delete_hint_shown: bool,
    picks: Vec<PickedPart>,
    /// Changes on an explicit selection, independently of passive topology rebinding.
    pick_intent: u64,
    /// Root selections made through a subpart do not request an all-edge modifier.
    part_owners: std::collections::HashSet<ItemId>,
    // Body-only Select hits (for example a section cap) have no feature name for Delete.
    unmapped_view_rows: std::collections::HashSet<ItemId>,
    editor: Option<Editor>,
    show_marks: bool,
    tool: Tool,
    section: inspect_view::SectionSettings,
    display: solid_viewport::Display,
    measurement: measurement::Measurement,
    worker: Option<DisplayWorker>,
    /// What the worker was last asked to build, so that a move alone asks for nothing.
    root_builds: combine::BuildList,
    nested_builds: combine::BuildList,
    nested_worker: Option<DisplayWorker>,
    failed_worker: Option<Worker>,
    history: history::History,
    modifier_worker: Option<Worker>,
    modifier_request: u64,
    pending_modifier: Option<finish::PendingModifier>,
    repair_view: Option<ItemId>,
    rollback: Option<ItemId>,
    rollback_sketches: Vec<ItemId>,
    extrusion_worker: Option<Worker>,
    revolve_worker: Option<Worker>,
    pending_revolve: Option<(u64, ItemId)>,
    pending_extrusion: Option<features::PendingExtrusion>,
    pending_pattern: Option<patterns::Pending>,
    mirror_pick: Option<patterns::MirrorPick>,
    section_worker: Option<Worker>,
    section_request: u64,
    pending_sections: Option<sections::Pending>,
    hole_inputs: HashMap<ItemId, Arc<Mesh>>,
    hole_entries: HashMap<ItemId, (solid_engine::FacePick, solid_engine::FacePick)>,
    shown_hole_face: Option<finish::HoleFace>,
    hole_draft: Option<(ItemId, u64, [f64; 2])>,
    sketch_face_query: Option<finish::SketchFaceQuery>,
    last_face_sketch: Option<(ItemId, u64)>,
    nested_measures: HashMap<ItemId, mass_properties::BodyMeasures>,
    part_sketches: HashMap<ItemId, part_sketch::Support>,
    sketch_frames: HashMap<ItemId, solid_engine::SketchFrame>,
    sketch_pick_target: Option<ItemId>,
    edge_hole: Option<finish::EdgeHole>,
    sketch_readout: std::cell::RefCell<Option<(u64, ItemId, String)>>,
    failures: HashMap<ItemId, solid_engine::BuildError>,
    bodies: HashMap<ItemId, BuiltBody>,
    /// Added or duplicated items awaiting their first build and visibility check.
    added: Vec<ItemId>,
    drag: Option<Vec<DragStart>>,
    drag_pivot: [f64; 3],
    /// The last text written to each field of the displayed item.
    shown_fields: Vec<(LiveId, Field, String)>,
    props_item: Option<ItemId>,
    asked: Option<Asked>,
    file: Option<PendingFile>,
    export_destination: Option<(solid_model::CheckedOutput, export::Format)>,
    preparing_stl: Option<export::PendingExport>,
    /// A command that would throw away unsaved changes was clicked once; again does it.
    confirm_discard: Option<Discard>,
}

impl State {
    fn selected_repair(&self) -> Option<ItemId> {
        if self.rollback.is_some() { return None; }
        let [id] = self.selection[..] else { return None };
        if self.headings.contains(&id) { return None; }
        let item = self.doc.item(id)?;
        if self.repair_view == Some(id) && !self.nested_plane_supports(id).is_empty() { return Some(id); }
        if self.doc.sketch_attachment(id).is_some_and(|a|self.doc.item(a.target).is_some()) && self.failures.contains_key(&id) { return Some(id); }
        ((item.suppressed || self.failures.contains_key(&id) && self.failed_input(id).is_none()) && matches!(item.kind,
            solid_model::Kind::Hole {..} | solid_model::Kind::Shell {..} |
            solid_model::Kind::Fillet {..} | solid_model::Kind::Chamfer {..})).then_some(id)
    }

    fn repair_input(&self) -> Option<ItemId> {
        if let Some(mode)=&self.edge_hole {if self.selection==[mode.id] && mode.revision==self.doc.revision(){return self.doc.inputs_of(mode.id).first().map(|i|i.id)}}
        let Some(id) = self.repair_view else { return self.rollback_body(); };
        if self.doc.item(id)?.reference_plane().is_some() {
            return self.nested_plane_supports(id).into_iter().next();
        }
        if let Some(a)=self.doc.sketch_attachment(id) { return Some(a.target); }
        if self.doc.item(id)?.suppressed { Some(id) }
        else { Some(self.doc.inputs_of(id).first()?.id) }
    }

    fn repair_inputs(&self) -> Vec<ItemId> {
        if let Some(id) = self.repair_view {
            if self.doc.item(id).is_some_and(|i| i.reference_plane().is_some()) {
                return self.nested_plane_supports(id);
            }
        }
        self.repair_input().into_iter().collect()
    }

    fn displayed_items(&self) -> Vec<&solid_model::Item> {
        let mut roots = self.doc.roots();
        let repair = self.repair_inputs();
        if self.rollback.is_some() && repair.len()==1 {
            let Some(stock) = self.doc.item(repair[0]) else { return roots };
            if let Some(root) = combine::root_of(&self.doc, stock.id) {
                if let Some(slot) = roots.iter_mut().find(|i| i.id == root.id) { *slot = stock; }
            }
            return roots;
        }
        if !repair.is_empty() {
            if self.repair_view.and_then(|id| self.doc.item(id)).is_some_and(|i| i.reference_plane().is_some()) {
                let owners: std::collections::HashSet<_> = repair.iter().filter_map(|&id| combine::root_of(&self.doc, id).map(|r| r.id)).collect();
                roots.retain(|r| !owners.contains(&r.id));
            } else {
                roots.clear();
            }
            roots.extend(repair.into_iter().filter_map(|id| self.doc.item(id)));
        }
        roots
    }

    fn scene_bodies(&self) -> Vec<SceneBody> {
        let repair = self.repair_inputs();
        self.displayed_items().into_iter()
            .filter(|item| item.visible || repair.contains(&item.id))
            .filter_map(|item| {
                let built = self.bodies.get(&item.id)?;

                Some(SceneBody {
                    id: item.id,
                    mesh: built.view.clone(),
                    matrix: self.scene_matrix(item),
                    color: item.color,
                })
            })
            .collect()
    }

    fn waiting_for_repair_input(&self) -> bool {
        self.repair_inputs().into_iter().any(|id| !self.bodies.get(&id).is_some_and(|body| body.current))
    }

    fn missing_input_notice(&self, id: ItemId) -> Option<String> {
        if self.bodies.get(&id).is_some_and(|body|body.current) || self.root_builds.pending.contains(&id) {
            return None;
        }
        self.failure_text(id).or_else(|| self.root_builds.finalized.contains(&id).then(||
            format!("{} could not supply a body to pick.", self.doc.item(id).map_or("The input", |i|i.name.as_str()))))
    }

    fn scene_to_publish(&self) -> Option<Vec<SceneBody>> {
        // Keep the installed GPU buffers until this selection has a pickable input.
        let history_view = self.rollback.is_some() && self.edge_hole.is_none() && self.repair_view.is_none();
        (history_view || !self.waiting_for_repair_input()).then(|| self.scene_bodies())
    }

    fn scene_matrix(&self, item:&solid_model::Item) -> solid_viewport::math::M34 {
        if self.repair_inputs().contains(&item.id) { features::world_matrix(&self.doc,item.id) }
        else { solid_engine::placement_matrix(item.position,item.rotation) }
    }

    fn selection_pivot(&self) -> Option<[f64; 3]> {
        let bodies = self.scene_bodies();
        solid_viewport::view::selection_pivot(bodies.iter().filter(|b| self.selection.contains(&b.id)))
    }

    fn clear_builds(&mut self) {
        self.lit_feature = None;
        self.headings.clear();
        self.repair_view = None;
        self.rollback = None;
        self.rollback_sketches.clear();
        if let Some(worker) = &self.failed_worker { worker.cancel(); }
        self.history = Default::default();
        self.sketch_frames.clear();
        self.part_sketches.clear();
        self.sketch_pick_target = None;
        self.edge_hole=None;
        self.bodies.clear();
        self.picks.clear();
        self.part_owners.clear();
        self.unmapped_view_rows.clear();
        self.clear_measurement();
        self.section = Default::default();
        self.nested_measures.clear();
        self.last_combination_notices.clear();
        self.hole_inputs.clear();
        self.hole_entries.clear();
        self.hole_draft = None;
        self.shown_hole_face = None;
        self.failures.clear();
        self.preparing_stl = None;
        self.export_destination = None;
        self.asked = None;
        self.root_builds.clear();
        self.nested_builds.clear();
    }

    fn drag_begin(&mut self) {
        self.begin_interaction(Interaction::Canvas);
        self.drag_pivot = self.selection_pivot().unwrap_or_default();
        self.drag = Some(self.doc.roots().into_iter()
            .filter(|item| item.visible && self.selection.contains(&item.id) && self.bodies.contains_key(&item.id))
            .map(|item| DragStart { id: item.id, position: item.position, rotation: item.rotation })
            .collect());
        self.doc.begin_group();
    }

    fn restore_drag_placements(&mut self) {
        for start in self.drag.iter().flatten() {
            self.doc.set_position(start.id, start.position);
            self.doc.set_rotation(start.id, start.rotation);
        }
    }

    fn rotate_drag(&mut self, axis: usize, degrees: f64) {
        let Some(starts) = &self.drag else { return };
        if degrees % 360.0 == 0.0 {
            self.restore_drag_placements();
            return;
        }
        let turn = rotate::about_axis(axis, degrees);
        let pivot = self.drag_pivot;
        for start in starts {
            let rotation = rotate::angles_of(&rotate::mul(&turn, &rotate::matrix_of(start.rotation)));
            let arm = [start.position[0] - pivot[0], start.position[1] - pivot[1], start.position[2] - pivot[2]];
            let arm = rotate::apply(&turn, arm);
            self.doc.set_rotation(start.id, rotation);
            self.doc.set_position(start.id, [pivot[0] + arm[0], pivot[1] + arm[1], pivot[2] + arm[2]]);
        }
    }

    fn retain_visible_selection(&mut self) {
        self.lit_feature=self.lit_feature.filter(|id| self.selection==[*id]);
        self.selection
            .retain(|id| combine::root_of(&self.doc, *id).is_some_and(|root| root.visible || !root.is_body()));
        self.headings.retain(|id| self.selection.contains(id) && self.doc.parent_of(*id).is_none());
        self.part_owners.retain(|id| self.selection.contains(id));
        self.unmapped_view_rows.retain(|id| self.selection.contains(id));
        self.check_rollback_selection();
        if self.edge_hole.as_ref().is_some_and(|p|self.selection!=[p.id]||p.revision!=self.doc.revision()||self.tool!=Tool::Select){self.edge_hole=None;}
        self.repair_view = self.selected_repair();
        let input = self.repair_input();
        let sketch_pick = self.sketch_pick_target.is_some_and(|id| self.selection == [id]);
        self.picks.retain(|p| sketch_pick || input == Some(p.body) || self.selection.contains(&p.body) && self.doc.parent_of(p.body).is_none());
    }

    fn set_visible(&mut self, id: ItemId, visible: bool) -> String {
        if self.doc.parent_of(id).is_some() {
            return "Show or hide the whole body in the list".into();
        }
        self.doc.set_visible(id, visible);
        self.retain_visible_selection();
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        format!("{} {}", if visible { "Shown" } else { "Hidden" }, self.doc.part_name(id).as_deref().unwrap_or(&item.name))
    }

    fn set_colour(&mut self, id: ItemId, colour: [u8; 3]) -> String {
        self.doc.set_color(id, colour);
        let Some(item) = self.doc.item(id) else { return "Object no longer exists".into() };
        let [r, g, b] = colour;
        let heading = self.headings.contains(&id).then(|| self.doc.part_name(id)).flatten();
        format!("Recoloured {} to #{r:02X}{g:02X}{b:02X}", heading.as_deref().unwrap_or(&item.name))
    }

    fn pending_feature_name(&self) -> Option<String> {
        if let Some(p) = &self.pending_modifier { return Some(format!("{:?}", p.tool())); }
        if let Some(p) = &self.pending_pattern { return Some(p.tool().label().into()); }
        if let Some(p) = &self.pending_sections { return Some(format!("{:?}", p.command)); }
        if let Some(pending) = &self.pending_extrusion { return Some(pending.name().into()); }
        self.pending_revolve.map(|_| "Revolve".into())
    }

    fn selection_status(&self) -> String {
        match self.selection.as_slice() {
            [] => "Nothing selected".into(),
            [id] => {
                if self.headings.contains(id) {
                    if let Some(name)=self.doc.part_name(*id) { return format!("Selected {name}"); }
                }
                if let Some(reason) = self.failure_text(*id) { return reason; }
                let name = &self.doc.item(*id).unwrap().name;
                self.combination_notice(*id).map_or_else(|| format!("Selected {name}"), |note| format!("Selected {name}. {note}"))
            }
            ids => format!("Selected {} objects", ids.len()),
        }
    }

    fn select_all(&mut self) {
        self.lit_feature = None;
        self.headings.clear();
        self.pick_intent += 1;
        self.part_owners.clear();
        self.unmapped_view_rows.clear();
        self.selection = self.doc.roots().into_iter().filter(|i| i.visible || !i.is_body()).map(|i| i.id).collect();
    }

    fn file_refusal(&self, command: Command) -> Option<&'static str> {
        let file = self.file.as_ref()?;
        match command {
            Command::Fit | Command::View(_) | Command::Perspective | Command::Display(_) | Command::Section => None,
            _ => Some(file.operation.message()),
        }
    }

    fn is_modified(&self) -> bool {
        self.editor.as_ref().is_some_and(|e| e.drawing.in_progress()) || self.doc.is_modified()
    }

    /// Only a repeat can confirm discarding. The canvas and On Face still belong to
    /// the face picker until a command or Escape takes control.
    fn begin_interaction(&mut self, input: Interaction) -> bool {
        if self.confirm_discard.is_some_and(|kind| input != Interaction::Request(kind)) {
            self.confirm_discard = None;
            if matches!(self.asked, Some(Asked::OpenSelected(_))) { self.asked = None; }
        }
        matches!(input, Interaction::Request(_) | Interaction::Command | Interaction::Escape)
            && self.end_section_face()
    }

    fn command_allowed(&mut self, command: Command) -> bool {
        let ends_press = match command {
            Command::Tool(t) => self.drag.is_some() && t != self.tool,
            Command::Sketch(SketchCommand::Arc) => self.editor.as_ref().is_some_and(|e| e.drag.is_some()),
            Command::Sketch(SketchCommand::Tool(t)) =>
                self.editor.as_ref().is_some_and(|e| e.drag.is_some() && t != e.drawing.tool),
            _ => false,
        };
        if !self.accepts_commands() && !ends_press {
            return false;
        }
        if let Command::Discard(kind) = command {
            let modified = matches!(kind, Discard::Backup | Discard::Reload) || self.is_modified();
            return may_discard(&mut self.confirm_discard, Some(kind), modified);
        }
        true
    }

    fn current_result(&self, built: solid_engine::Built) -> Option<solid_engine::Built> {
        (built.revision == self.root_builds.revision).then_some(built)
    }

    fn sync_build_drag(&self) {
        let dragging = !self.accepts_commands();
        for worker in [&self.worker, &self.nested_worker].into_iter().flatten() {
            worker.set_dragging(dragging);
        }
    }

    fn accepts_commands(&self) -> bool {
        self.drag.is_none() && !self.editor.as_ref().is_some_and(|e| e.drag.is_some())
    }
}

impl Default for State {
    fn default() -> Self {
        State {
            doc: Document::new(),
            path: None,
            initial_link_target: None,
            save_conflict: None,
            disk_version: None,
            open_document: None,
            lease_warning_shown: false,
            open_elsewhere: None,
            selection: Vec::new(),
            headings: Default::default(),
            lit_feature: None,
            last_combination_notices: HashMap::new(),
            delete_hint_shown: false,
            picks: Vec::new(),
            pick_intent: 0,
            part_owners: Default::default(),
            unmapped_view_rows: Default::default(),
            editor: None,
            show_marks: true,
            tool: Tool::Select,
            section: Default::default(),
            display: Default::default(),
            measurement: Default::default(),
            worker: None,
            root_builds: Default::default(),
            nested_builds: Default::default(),
            nested_worker: None,
            failed_worker: None,
            history: Default::default(),
            modifier_worker: None,
            modifier_request: 0,
            pending_modifier: None,
            repair_view: None,
            rollback: None,
            rollback_sketches: Vec::new(),
            extrusion_worker: None,
            revolve_worker: None,
            pending_revolve: None,
            pending_extrusion: None,
            pending_pattern: None,
            mirror_pick: None,
            section_worker: None,
            section_request: 0,
            pending_sections: None,
            hole_inputs: HashMap::new(),
            hole_entries: HashMap::new(),
            shown_hole_face: None,
            hole_draft: None,
            sketch_face_query: None,
            last_face_sketch: None,
            nested_measures: HashMap::new(),
            sketch_frames: HashMap::new(),
            part_sketches: HashMap::new(),
            sketch_pick_target: None,
            edge_hole: None,
            sketch_readout: Default::default(),
            failures: HashMap::new(),
            bodies: HashMap::new(),
            added: Vec::new(),
            drag: None,
            drag_pivot: [0.; 3],
            shown_fields: Vec::new(),
            props_item: None,
            asked: None,
            file: None,
            export_destination: None,
            preparing_stl: None,
            confirm_discard: None,
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[live]
    constraint_row: ScriptObjectRef,
    #[rust]
    s: State,
    #[rust] inspector: Option<feature_dimensions::Inspector>,
    #[rust]
    files: Option<working_files::Files>,
    #[rust] clean_close: bool,
    #[rust] closing: Closing,
    #[rust] close_prompt: Option<close_prompt::ClosePrompt>,
    #[rust]
    committed_sketches: Vec<solid_viewport::SceneSketch>,
    #[rust]
    sketch_fill: solid_engine::SketchFillCache,
    #[rust]
    sketch_frame: Option<(ItemId, solid_viewport::SketchPlane)>,
    #[rust]
    dimension_value_focus: bool,
    #[rust]
    replacements: Option<replacement::Mailbox>,
    #[rust]
    builds_waiting_for_release: bool,
    #[rust]
    pending_hole_fields: Option<replacement::PendingHoleFields>,
    #[rust] edge_reply:Option<finish::EdgeReply>,
    #[rust]
    pending_face_sketch: Option<finish::PendingFaceSketch>,
    #[rust]
    pending_plane: Option<planes::PendingPlane>,
    #[rust] pending_sketch_hint: Option<(u64, std::sync::mpsc::Receiver<Option<String>>)>,
    #[rust]
    displayed_revision: u64,
    #[rust]
    build_view: (Option<ItemId>, Vec<ItemId>),
    #[rust]
    sketch_selection: Vec<ItemId>,
    #[rust]
    edit_status: Option<EditStatus>,
    #[rust]
    hole_creation_notice: Option<(ItemId, u64)>,
    #[rust]
    #[rust]
    waiting_for_field: Option<(Command, u64, Vec<ItemId>)>,
}

/// A number as the panels show it: up to three decimals, no trailing zeros.
fn show_number(v: f64) -> String {
    let mut text = format!("{v:.3}");
    while text.contains('.') && (text.ends_with('0') || text.ends_with('.')) {
        text.pop();
    }
    if text == "-0" {
        text = "0".into();
    }
    text
}

fn launch_path(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<PathBuf> {
    args.find(|arg| !arg.as_encoded_bytes().starts_with(b"--")).map(PathBuf::from)
}

fn dialog_destination(mut path: PathBuf, extension: &str) -> (PathBuf, WriteMode) {
    if path.extension().is_none() && path.set_extension(extension) {
        (path, WriteMode::CreateNew)
    } else {
        (path, WriteMode::Replace)
    }
}

#[derive(Clone, Copy)]
enum Field {
    Name,
    PartName,
    Driving(ItemId, feature_dimensions::Driver),
    Size(usize),
    Position(usize),
    Rotation(usize),
    Outline(solid_model::OutlineId, usize),
    Point(u32, usize),
    Dimension(u32),
    Density,
    ExtrusionEnd,
}

fn apply_field(doc: &mut Document, id: ItemId, field: Field, text: &str) -> String {
    if let Field::Driving(owner, driver) = field { return apply_field(doc, owner, driver.field(), text); }
    let Some(item) = doc.item(id) else { return "Object no longer exists".into() };
    let text = text.trim();
    if matches!(field, Field::PartName) {
        if text.is_empty() { return format!("Name cannot be empty. Kept {}", doc.part_name(id).unwrap_or_default()); }
        doc.rename_part(id, text);
        return format!("Renamed part to {text}");
    }
    if matches!(field, Field::ExtrusionEnd) {
        return extrusion_ends::edit_end(doc, id, text, None);
    }
    if matches!(field, Field::Name) {
        if text.is_empty() {
            return format!("Name cannot be empty. Kept {}", item.name);
        }
        doc.rename(id, text);
        return format!("Renamed to {text}");
    }
    if let Field::Outline(outline, i) = field {
        return features::edit_outline(doc, id, outline, i, text);
    }
    if let (Field::Size(1), solid_model::Kind::Revolve { sketch, .. }) = (field, &item.kind) {
        return features::edit_axis(doc, id, *sketch, text);
    }
    if let Field::Size(index) = field {
        if let solid_model::Kind::Rib {flipped,..} = item.kind {
            return match read_value(text,Quantity::Length) {
                Ok(t) if t > 0. => {doc.set_rib(id,t,flipped);format!("Thickness {t} mm")}
                Ok(_) => "Rib thickness must be positive".into(), Err(e)=>e.message(text)
            };
        }
        if item.reference_plane().is_some() { return planes::edit(doc, id, index, text); }
        if matches!(item.kind, solid_model::Kind::Pattern { .. } | solid_model::Kind::Mirror { .. }) {
            return patterns::edit_size(doc, id, index, text);
        }
        if item.kind.is_modifier() {
            return finish::edit_size(doc, id, index, text, None);
        }
    }
    let quantity = match (field, &item.kind) {
        (Field::Density, _) => Quantity::Scalar,
        (Field::Size(1), solid_model::Kind::Combine { .. }) => Quantity::Length,
        (Field::Rotation(_), _) | (Field::Size(0), solid_model::Kind::Revolve { .. })
        | (Field::Size(1), solid_model::Kind::Extrude { .. }) => Quantity::Angle,
        (Field::Dimension(k), _) if features::sketch(doc, id).is_some_and(|sketch| {
            matches!(dimensions::lookup(&sketch.constraints, k), Some(solid_engine::Constraint::Angle(..)))
        }) => Quantity::Angle,
        _ => Quantity::Length,
    };
    let value = match read_value(text, quantity) {
        Ok(value) => value,
        Err(error) => {
            let message = error.message(text);
            return if matches!(field, Field::Dimension(_) | Field::Point(..)) {
                dimensions::with_state(doc, id, message)
            } else {
                message
            };
        }
    };
    let shown = show_number(value);
    match field {
        Field::Point(p, axis) => {
            let Some(mut target) = features::sketch(doc, id).and_then(|s| dimensions::lookup(&s.points, p)) else {
                return "Point no longer exists".into();
            };
            target[axis] = value;
            dimensions::move_point(doc, id, p, target)
        }
        Field::Dimension(k) => {
            sketch_timing::dimension();
            let message = match doc.sketch_set_dimension(id, k, value) {
                Ok(()) => doc.sketch_constraint_name(id, k).unwrap(),
                Err(reason) => reason,
            };
            dimensions::with_state(doc, id, message)
        }
        Field::Size(i) => {
            if i == 1 && doc.extrusion_settings(id).is_some() {
                return match doc.set_extrusion_depth(id, value) {
                    Ok(()) => format!("Blind depth {} mm", show_number(value)),
                    Err(reason) => reason,
                };
            }
            if matches!(item.kind, solid_model::Kind::Extrude { .. }) {
                if i == 1 {
                    return match doc.set_extrude_draft(id, value) {
                        Ok(()) => format!("Draft {shown} degrees"),
                        Err(reason) => reason,
                    };
                }
                return match doc.set_extrusion_depth(id, value) {
                    Ok(()) => format!("Depth {shown} mm"),
                    Err(reason) => reason,
                };
            }
            if matches!(item.kind, solid_model::Kind::Revolve { .. }) {
                if value <= 0. || value > 360. {
                    return "Angle must be greater than zero and at most 360 degrees".into();
                }
                doc.set_revolve(id, value);
                return format!("Angle {shown} degrees");
            }
            let Some(primitive) = item.shape() else { return "A combination has no size fields".into() };
            let (caption, old) = primitive.params()[i];
            let Some(shape) = primitive.with_param(i, value) else {
                return format!("{caption} cannot be \"{text}\"; it stays {}", show_number(old));
            };
            doc.set_shape(id, shape);
            format!("{caption} {shown} mm")
        }
        Field::Position(i) => {
            let mut p = item.position;
            p[i] = value;
            doc.set_position(id, p);
            format!("Position {} {shown} mm", ["X", "Y", "Z"][i])
        }
        Field::Rotation(i) => {
            let mut r = item.rotation;
            r[i] = value;
            doc.set_rotation(id, r);
            format!("Rotation {} {shown} degrees", ["X", "Y", "Z"][i])
        }
        Field::Density => {
            if value <= 0. { return "Density must be greater than zero".into(); }
            doc.set_density(id, value);
            format!("Density {shown} g/cm³")
        }
        Field::ExtrusionEnd | Field::Driving(..) | Field::Outline(..) | Field::Name | Field::PartName => unreachable!(),
    }
}

enum FieldExit {
    Return(String),
    Blur(String),
    Escape,
}

impl FieldExit {
    fn focuses_view(&self) -> bool {
        !matches!(self, Self::Blur(_))
    }

    fn finish_displayed(self, state: &mut State, id: ItemId, field: Field, shown: &str) -> Option<String> {
        if matches!(&self, Self::Blur(text) if text == shown) {
            return None;
        }
        if matches!(field, Field::Outline(..) | Field::Point(..) | Field::Dimension(_)) {
            if let Some(pose) = state.display_pose(id) {
                return state
                    .doc
                    .edit_on_part(id, Some(&pose), |d| Ok(self.finish(d, id, field, shown)))
                    .unwrap_or_else(Some);
            }
        }
        if let (Field::ExtrusionEnd, Self::Return(text) | Self::Blur(text)) = (field, &self) {
            return (shown != text).then(|| {
                let face = state.extrusion_end_face(id);
                extrusion_ends::edit_end(&mut state.doc, id, text, face)
            });
        }
        self.finish_on_face(
            &mut state.doc,
            id,
            field,
            shown,
            state.shown_hole_face.as_ref(),
            &mut state.hole_draft,
        )
    }

    fn finish_on_face(
        self,
        doc: &mut Document,
        id: ItemId,
        field: Field,
        shown: &str,
        face: Option<&finish::HoleFace>,
        draft: &mut Option<(ItemId, u64, [f64; 2])>,
    ) -> Option<String> {
        if matches!(self, Self::Escape) {
            *draft = None;
        }
        if let (Some(face), Field::Size(i @ (0..=1 | 4..=7)), Self::Return(text) | Self::Blur(text)) = (face, field, &self) {
            if matches!(doc.item(id)?.kind, solid_model::Kind::Hole { .. }) {
                return (shown != text).then(|| finish::edit_size(doc, id, i, text.trim(), Some(&face.0)));
            }
        }
        if let (Field::Size(i @ 2..=3), Self::Return(text) | Self::Blur(text)) = (field, &self) {
            if let solid_model::Kind::Hole { at, .. } = doc.item(id)?.kind {
                if shown == text {
                    return None;
                }
                let Some(face) = face else {
                    return Some("Pick a flat face on the input and press Use Pick to place the hole".into());
                };
                let value = match read_value(text.trim(), Quantity::Length) {
                    Ok(value) => value,
                    Err(error) => return Some(error.message(text)),
                };
                let edge_distances = doc.hole_edge_distances(id);
                if edge_distances.is_some() && value < 0. {
                    return Some("An edge distance must be zero or greater.".into());
                }
                let mut uv = draft
                    .filter(|(hole, rev, _)| *hole == id && *rev == doc.revision())
                    .map_or_else(
                        || edge_distances.unwrap_or_else(|| face.coordinates(at)),
                        |(_, _, uv)| uv,
                    );
                uv[i - 2] = value;
                let message = format!(
                    "{} {} mm",
                    (if edge_distances.is_some() {
                        ["Edge 1", "Edge 2"]
                    } else {
                        ["X", "Y"]
                    })[i - 2],
                    show_number(value)
                );
                if edge_distances.is_some() {
                    return Some(match face.0.at_edge_distances(&doc.item(id)?.pick_names, uv) {
                        Ok((pick, names)) => {
                            doc.begin_group();
                            doc.set_hole_pick(id, pick);
                            doc.set_pick_names(id, names);
                            doc.end_group();
                            *draft = None;
                            message
                        }
                        Err(err) => {
                            *draft = Some((id, doc.revision(), uv));
                            format!(
                                "{}. Edit the distances or press Escape to cancel.",
                                err.message.trim_end_matches('.')
                            )
                        }
                    });
                }
                return Some(match face.commit_offset(doc, id, uv, message) {
                    Ok(message) => {
                        *draft = None;
                        message
                    }
                    Err(_) => {
                        *draft = Some((id, doc.revision(), uv));
                        "Centre outside the face. Edit the other coordinate or press Escape to cancel.".into()
                    }
                });
            }
        }
        self.finish(doc, id, field, shown)
    }

    fn finish(self, doc: &mut Document, id: ItemId, field: Field, shown: &str) -> Option<String> {
        match self {
            Self::Escape => Some("Edit cancelled".into()),
            Self::Return(text) | Self::Blur(text) => commit_field(doc, id, field, shown, &text),
        }
    }
}

fn commit_field(doc: &mut Document, id: ItemId, field: Field, shown: &str, text: &str) -> Option<String> {
    (text != shown).then(|| apply_field(doc, id, field, text))
}

fn display_worker() -> DisplayWorker { DisplayWorker::new(SignalToUI::set_ui_signal) }

fn build_worker() -> std::io::Result<Worker> {
    Worker::new(Box::new(MeshEngine::for_command()), Box::new(SignalToUI::set_ui_signal))
}

fn ensure_build_worker(worker: &mut Option<Worker>) -> Result<(), String> {
    if worker.is_none() || worker.as_ref().and_then(Worker::failure).is_some() {
        *worker = Some(build_worker().map_err(|error| format!("The engine worker could not start: {error}"))?);
    }
    Ok(())
}

#[cfg(test)]
thread_local! { static VIEW_MESH_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn view_mesh(mesh: &Mesh) -> MeshData {
    #[cfg(test)]
    VIEW_MESH_BUILDS.with(|n| n.set(n.get() + 1));
    MeshData {
        positions: mesh.positions.clone(),
        normals: mesh.normals.clone(),
        indices: mesh.indices.clone(),
        edges: mesh.edges.clone(),
        min: mesh.min,
        max: mesh.max,
        edge_of: mesh.edge_of.clone(),
        face_of: mesh.face_of.clone(),
    }
}

/// The name a document shows in the title bar.
fn title_of(path: &Option<PathBuf>, modified: bool) -> String {
    let name = path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Untitled".into());
    format!("{name}{} - Solid", if modified { " *" } else { "" })
}

fn shortcut(key_code: KeyCode, modifiers: KeyModifiers, field_focused: bool) -> Option<Command> {
    if field_focused { return None; }
    let modifier = modifiers.logo || modifiers.control;
    let command = match key_code {
        KeyCode::KeyZ if modifier && modifiers.shift => Command::Redo,
        KeyCode::KeyZ if modifier => Command::Undo,
        KeyCode::KeyY if modifier => Command::Redo,
        KeyCode::KeyS if modifier && modifiers.shift => Command::SaveAs,
        KeyCode::KeyS if modifier => Command::Save,
        KeyCode::KeyO if modifier => Command::Discard(Discard::Open),
        KeyCode::KeyN if modifier => Command::Discard(Discard::New),
        KeyCode::KeyD if modifier => Command::Duplicate,
        KeyCode::KeyA if modifier => Command::SelectAll,
        KeyCode::Delete if modifiers.shift => Command::DeletePart,
        KeyCode::Delete | KeyCode::Backspace => Command::Delete,
        KeyCode::Escape => Command::Pick(None, false),
        KeyCode::KeyF => Command::Fit,
        KeyCode::KeyQ if !modifiers.logo => Command::Tool(Tool::Select),
        KeyCode::KeyW => Command::Tool(Tool::Move),
        KeyCode::KeyE => Command::Tool(Tool::Rotate),
        _ => return None,
    };
    Some(command)
}

// A worker can answer the same edit in more than one frame. Keep the command's own
// answer until another interaction takes its place, and replace only the build detail.
struct EditStatus {
    revision: u64,
    answer: String,
    consequence: Option<String>,
}

impl EditStatus {
    fn message(&self) -> String {
        let Some(detail) = &self.consequence else { return self.answer.clone() };
        let answer = self.answer.strip_suffix(". Shift+Delete removes the whole part").unwrap_or(&self.answer);
        format!("{}. {detail}", answer.trim_end_matches('.'))
    }
}

impl App {
    fn status(&mut self, cx: &mut Cx, text: &str) {
        let revision = self.s.doc.revision();
        self.hole_creation_notice = None;
        self.edit_status = (revision != self.displayed_revision && (self.s.doc.can_undo() || self.s.doc.can_redo()))
            .then(|| EditStatus { revision, answer: text.to_owned(), consequence: None });
        self.show_status(cx, text);
    }

    fn hole_status_ready(&mut self, cx: &mut Cx, text: String) {
        self.hole_creation_notice = None;
        let message = match self.edit_status.as_mut().filter(|e| e.revision == self.s.doc.revision()) {
            Some(edit) => {
                edit.answer = text;
                edit.message()
            }
            None => text,
        };
        self.show_status(cx, &message);
    }

    fn build_status(&mut self, cx: &mut Cx, detail: String) {
        let message = match self.edit_status.as_mut().filter(|e| e.revision == self.s.doc.revision()) {
            Some(edit) => {
                edit.consequence = Some(detail);
                edit.message()
            }
            None => detail,
        };
        self.show_status(cx, &message);
    }

    fn show_status(&mut self, cx: &mut Cx, text: &str) {
        self.pending_sketch_hint = None;
        let closing;
        let text = match (&self.s.file, self.closing) {
            (Some(_), Closing::AfterSave(kind)) => {
                let again = if kind == Discard::Quit { "Quit" } else { "Close" };
                closing = format!("Saving ... Solid will close when the file is written. {again} again to close without waiting");
                &closing
            }
            (Some(file), _) => file.operation.message(),
            (None, _) => text,
        };
        self.ui.label(cx, ids!(status)).set_text(cx, text);
        self.ui.widget(cx, ids!(sketch_status)).set_visible(cx, false);
        self.ui.widget(cx, ids!(hint)).set_visible(cx, !self.s.measuring());
    }

    /// Refresh after an edit, a selection change or a change of tool.
    fn document_changed(&mut self, cx: &mut Cx) {
        self.refresh_document(cx, false);
    }

    fn refresh_document(&mut self, cx: &mut Cx, recovered_inputs: bool) {
        if let Some(previous) = self.s.take_stale_measurement() {
            if self.ui.label(cx, ids!(status)).text() == previous.status() {
                self.status(cx, &self.s.measurement.status());
            }
        }
        let edited = self.displayed_revision != self.s.doc.revision();
        if self.s.confirm_discard == Some(Discard::Reload) && edited {
            self.s.confirm_discard = None;
        }
        self.displayed_revision = self.s.doc.revision();
        let previous_root_revision = self.s.root_builds.revision;
        let s = &mut self.s;
        s.added.retain(|id| s.doc.parent_of(*id).is_none() && s.doc.item(*id).is_some_and(|i| i.visible));
        s.retain_visible_selection();
        let build_view = (s.rollback, s.repair_inputs());
        let view_changed = self.build_view != build_view;
        self.build_view = build_view;
        let plan = edited || view_changed || recovered_inputs;
        let mut display_failure = None;
        let notice = s.rollback_notice();
        let banner = self.ui.label(cx, ids!(rollback_status));
        if let Some(anchor) = s.rollback.and_then(|id| s.doc.item(id)) {
            banner.set_text(cx, &format!("Rolled back to before {}. {}", anchor.name, export::ROLL_FORWARD));
        }
        banner.set_visible(cx, notice.is_some());
        self.ui.widget(cx, ids!(roll_forward)).set_visible(cx, notice.is_some());
        s.doc.remember_rows(&s.selection, &s.headings);
        if let Some(e) = &mut s.editor {
            if let Some(sk) = features::sketch(&s.doc, e.id).filter(|_| s.selection == [e.id]) {
                e.picked.retain(|pick| pick.exists(sk));
                e.remember_fillet_value(sk);
            } else {
                s.editor = None;
            }
        }
        s.sync_build_drag();
        if let Some(mut job) = plan.then(|| s.next_job()).flatten() {
            // Successful modifier validation already supplied the new root's mesh.
            job.bodies.retain(|(id, _)| !s.bodies.get(id).is_some_and(|b| b.current
                && (s.root_builds.finalized.contains(id)
                    || b.mesh.named_root == Some(*id) && !s.root_builds.pending.contains(id))));
            if let Some(worker) = &mut s.worker {
                if worker.stopped() {
                    display_failure = worker.take_failure();
                    *worker = display_worker();
                }
                s.root_builds.mark_pending(&job, worker.refines());
                worker.submit_with_previous(job, |id| s.bodies.get(&id).map(|body| body.mesh.as_ref()));
            }
        }
        let nested = if plan { s.nested_job() } else { s.selected_nested_job() };
        if let Some(mut job) = nested {
            job.bodies.retain(|(id, _)| !s.nested_builds.finalized.contains(id));
            if !job.bodies.is_empty() || s.nested_worker.is_some() {
                let dragging = !s.accepts_commands();
                let worker = s.nested_worker.get_or_insert_with(display_worker);
                if worker.stopped() {
                    display_failure = worker.take_failure().or(display_failure);
                    *worker = display_worker();
                }
                worker.set_dragging(dragging);
                s.nested_builds.mark_pending(&job, worker.refines());
                worker.submit(job);
            }
        }
        let repair_error = if plan { s.request_failed_previews().err() } else { None };
        let modifier_pending = s.pending_modifier.is_some() || s.pending_pattern.is_some();
        if s.pending_modifier.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_modifier = None;
        }
        if s.pending_pattern.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_pattern = None;
        }
        if modifier_pending && s.pending_modifier.is_none() && s.pending_pattern.is_none() {
            if let Some(worker) = &s.modifier_worker { worker.cancel(); }
        }
        if s.pending_sections.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_sections = None;
            if let Some(worker) = &s.section_worker { worker.cancel(); }
        }
        if s.pending_revolve.is_some_and(|(rev, sk)| rev != s.doc.revision() || s.selection != [sk] || s.editor.is_some()) {
            s.pending_revolve = None;
            if let Some(worker) = &s.revolve_worker { worker.cancel(); }
        }
        if s.pending_extrusion.as_ref().is_some_and(|pending| !pending.current(s)) {
            s.pending_extrusion = None;
            if let Some(worker) = &s.extrusion_worker { worker.cancel(); }
        }
        let sketch_selection: Vec<_> = s.selection.iter().copied()
            .filter(|&id| features::sketch(&s.doc, id).is_some()).collect();
        let sketch_changed = self.sketch_selection != sketch_selection;
        self.sketch_selection = sketch_selection;
        if self.s.root_builds.revision != previous_root_revision { self.cancel_replacements(cx); }
        self.refresh_driving_dimensions();
        if plan { self.show_scene(cx); } else { self.refresh_scene_selection(cx); }
        let editor_changed = self.s.editor.is_some() || self.sketch_frame.is_some();
        if plan || sketch_changed || editor_changed { self.refresh_sketches(cx); }
        if plan {
            self.refresh_panels(cx);
        } else {
            self.refresh_selection_panels(cx);
            if editor_changed { self.refresh_title(cx); }
        }
        if let Some(error) = repair_error { self.show_status(cx, &error); }
        if let Some(error) = display_failure { self.build_status(cx, error); }
    }

    /// Only visible roots with a preview can be drawn or picked.
    fn show_scene(&mut self, cx: &mut Cx) {
        if let Some(scene) = self.s.scene_to_publish() {
            self.ui.solid_viewport(cx, ids!(viewport)).set_scene(cx, scene);
        }
        self.refresh_scene_selection(cx);
    }

    fn refresh_scene_selection(&mut self, cx: &mut Cx) {
        if self.s.editor.is_some() {
            self.s.section.picking_face = false;
        }
        let s = &self.s;
        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        self.sync_view_settings(cx);
        self.sync_mirror_pick(cx);
        let (selected, marked) = s.view_selection();
        viewport.set_selection(cx, &selected);
        viewport.set_marked(cx, &marked);
        viewport.set_tool(cx, match s.tool {
            Tool::Select | Tool::Measure => solid_viewport::Tool::Select,
            Tool::Move => solid_viewport::Tool::Move,
            Tool::Rotate => solid_viewport::Tool::Rotate,
        });
        viewport.set_part_picking(cx, s.part_picking() && !s.waiting_for_repair_input());
        viewport.set_surface_picking(cx, s.measuring());
        viewport.set_picked_parts(cx, s.highlighted_parts());
        if s.editor.is_none() && s.doc.has_planes() {
            self.refresh_measure_overlay(cx);
        }
    }

    // Commit a dirty field to its rendered owner. Some(false) means the field
    // still holds a draft or an equivalent spelling and must remain visible.
    fn commit_reply_field(&mut self, cx: &mut Cx) -> Option<bool> {
        let id = self.s.props_item?;
        let revision = self.s.doc.revision();
        for (key, field, ref shown) in self.s.shown_fields.clone() {
            let text = self.ui.text_input(cx, &[key]).text();
            if let Some(message) = FieldExit::Blur(text).finish_displayed(&mut self.s, id, field, shown) {
                let changed = revision != self.s.doc.revision();
                if changed { self.document_changed(cx); } else { self.status(cx, &message); }
                return Some(changed);
            }
        }
        None
    }

    fn ready_for_reply(&mut self, cx: &mut Cx, command: Command) -> bool {
        match self.commit_reply_field(cx) {
            None => true,
            Some(true) => {
                self.execute_command(cx, command);
                false
            }
            Some(false) => {
                self.waiting_for_field = Some((command, self.s.doc.revision(), self.s.selection.clone()));
                false
            }
        }
    }

    fn apply_feature_reply(
        &mut self,
        cx: &mut Cx,
        reply: solid_engine::Built,
        finish: fn(&mut State, solid_engine::Built) -> Option<String>,
    ) {
        let revision = self.s.doc.revision();
        let request = self.s.modifier_request;
        let Some(message) = finish(&mut self.s, reply) else {
            // A pattern's source reply starts its second worker stage.
            if self.s.modifier_request == request {
                self.status(cx, "Command result could not be applied to the requested inputs");
            }
            return;
        };
        let created = self.s.selection.first().and_then(|id| self.s.doc.item(*id))
            .filter(|i| message.starts_with("Created ") && revision != self.s.doc.revision() && matches!(i.kind, solid_model::Kind::Hole { .. }));
        if let Some(hole) = created {
            let id = hole.id;
            self.status(cx, &format!("Preparing {} coordinates", hole.name));
            self.hole_creation_notice = Some((id, self.s.doc.revision()));
        } else {
            self.status(cx, &message);
        }
        self.document_changed(cx);
    }

    fn finish_hole_notice(&mut self, cx: &mut Cx) {
        let Some((id, revision)) = self.hole_creation_notice else { return };
        if self.s.props_item != Some(id) || self.s.doc.revision() != revision {
            self.hole_creation_notice = None;
        } else if self.s.shown_hole_face.is_some() {
            self.hole_status_ready(cx, format!("Created {}", self.s.doc.item(id).unwrap().name));
        }
    }

    fn stale_feature_reply(&mut self, cx: &mut Cx) {
        self.status(cx, "Feature cancelled because its document or selection changed");
    }

    /// Takes what the worker has finished.
    fn take_built(&mut self, cx: &mut Cx) {
        // Leave replies in their generation-checked queues until the release actions have run.
        self.builds_waiting_for_release = cx.fingers.any_areas_captured() || !self.s.accepts_commands();
        if self.builds_waiting_for_release { return; }
        let mut failures = self.s.take_command_worker_failures();
        if !failures.is_empty() { self.refresh_selection_panels(cx); }
        failures.extend(self.s.worker.iter().chain(&self.s.nested_worker).filter_map(DisplayWorker::take_failure));
        let edge_worker_stopped = self.take_edge_hole(cx);
        if let Some(reply) = self.s.modifier_worker.as_ref().and_then(Worker::poll) {
            let command = self.s.pending_pattern.as_ref().filter(|p| p.current(&self.s))
                .map(|p| Command::Pattern(p.tool())).or_else(|| self.s.pending_modifier.as_ref()
                    .filter(|p| p.current(&self.s)).map(|p| p.command()));
            if reply.revision != self.s.modifier_request {
                self.status(cx, "Feature result superseded by a newer command");
            } else if let Some(cmd) = command {
                if self.ready_for_reply(cx, cmd) { self.apply_feature_reply(cx, reply, State::modifier_reply); }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.section_worker.as_ref().and_then(Worker::poll) {
            let command = self.s.pending_sections.as_ref().filter(|p| p.current(&self.s)).map(|p| p.command);
            if reply.revision != self.s.section_request {
                self.status(cx, "Feature result superseded by a newer command");
            } else if let Some(cmd) = command {
                if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Sections(cmd))) {
                    self.apply_feature_reply(cx, reply, State::finish_section);
                }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.extrusion_worker.as_ref().and_then(Worker::poll) {
            let feature = self.s.pending_extrusion.as_ref()
                .filter(|pending| pending.revision == reply.revision && pending.current(&self.s))
                .map(features::PendingExtrusion::feature);
            if let Some(feature) = feature {
                if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Feature(feature))) {
                    self.apply_feature_reply(cx, reply, State::finish_extrusion);
                }
            } else { self.stale_feature_reply(cx); }
        }
        if let Some(reply) = self.s.revolve_worker.as_ref().and_then(Worker::poll) {
            let apply = reply.bodies.first().is_some_and(|(sk, _)| self.s.pending_revolve == Some((reply.revision, *sk)))
                && self.s.doc.revision() == reply.revision && self.s.editor.is_none()
                && reply.bodies.first().is_some_and(|(sk, _)| self.s.selection == [*sk]);
            if !apply { self.stale_feature_reply(cx); }
            else if self.ready_for_reply(cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve))) {
                self.apply_feature_reply(cx, reply, State::finish_revolve);
            }
        }
        let prior_measure = (!matches!(self.s.measurement, measurement::Measurement::Empty)).then(|| self.s.measurement.status());
        let mut build_errors = Vec::new();
        let mut changed = false;
        let mut scene_changed = false;
        let mut checked = Vec::new();
        while let Some(ready) = self.replacements.as_ref().and_then(|m| m.ready.try_recv().ok()) {
            let id = ready.item_id();
            let showing_pick = self.s.picks.last().is_some_and(|p| p.body == id)
                && self.ui.label(cx, ids!(status)).text() == self.s.picked_status();
            if self.publish_replacement(cx, ready, &mut failures) {
                scene_changed = true;
                checked.push(id);
                if showing_pick && !self.s.picks.is_empty() {
                    self.status(cx, &self.s.picked_status());
                }
            }
        }
        for (worker, builds) in [(&self.s.worker, &mut self.s.root_builds),
            (&self.s.nested_worker, &mut self.s.nested_builds)] {
            while let Some((revision, id)) = worker.as_ref().and_then(DisplayWorker::poll_retry) {
                if builds.revision == revision && builds.pending.contains(&id) {
                    builds.retrying.insert(id);
                    changed = true;
                }
            }
        }
        while let Some((built, final_answer)) = self.s.worker.as_ref().and_then(DisplayWorker::poll) {
            let Some(built) = self.s.current_result(built) else { continue };
            let mut ready = Vec::new();
            self.s.added.retain(|id| {
                if built.bodies.iter().any(|(built_id, _)| built_id == id) || self.s.bodies.get(id).is_some_and(|b| b.current) {
                    ready.push(*id);
                    false
                } else {
                    self.s.doc.item(*id).is_some()
                }
            });
            self.ui.solid_viewport(cx, ids!(viewport)).frame_additions(ready);
            for (id, result) in built.bodies {
                // Validation may already have supplied a current mesh for this recipe.
                if !final_answer && self.s.bodies.get(&id).is_some_and(|b| b.current) { continue; }
                if let (Some(old), Ok(mesh)) = (self.s.bodies.get(&id), &result) {
                    let has_pick = self.s.picks.iter().any(|p| p.body == id)
                        || self.s.measurement.anchors(id).iter().any(Option::is_some);
                    if (old.current || has_pick) && !Arc::ptr_eq(&old.mesh, mesh) {
                        // A newly picked named face can move in the edited recipe. Keep its
                        // picture until the named result can resolve it unambiguously.
                        if !final_answer && old.mesh.named_root.is_some() { continue; }
                        self.queue_replacement(cx, id, mesh.clone(), final_answer);
                        continue;
                    }
                }
                if final_answer { self.s.root_builds.finish(id); }
                checked.push(id);
                if result.is_err() {
                    failures.extend(self.s.clear_body_measurement(id));
                    if let Some(message) = self.s.accept_body(id, result) { build_errors.push((id, message)); }
                } else { failures.extend(self.s.accept_body(id, result)); }
                scene_changed = true;
            }
        }
        let update_history = scene_changed;
        if let Some(built) = self.s.failed_worker.as_ref().and_then(Worker::poll) {
            if built.revision == self.s.root_builds.revision {
                for (root, result) in built.bodies {
                    if let Ok(mesh) = result { self.s.accept_failed_preview(root, mesh); }
                }
                scene_changed = true;
            }
        }
        let answers: Vec<_> = self.s.history.receive.iter().flat_map(|rx| rx.try_iter()).collect();
        let mut restored_support = false;
        for answer in answers {
            if answer.revision == self.s.root_builds.revision && answer.document == self.s.doc.revision() {
                restored_support |= !answer.history.omitted.is_empty() && self.s.doc.items().iter()
                    .any(|i| i.reference_plane().is_some() || self.s.doc.sketch_attachment(i.id).is_some_and(|a| answer.history.rows.contains_key(&a.target)));
                failures.extend(self.s.install_history(answer));
                scene_changed = true;
            }
        }
        if let Some(exit) = worker_failures::retire(&mut self.s.failed_worker) {
            if self.s.history.receive.take().is_some() {
                failures.push(format!("The feature history and repair preview {exit}"));
                changed = true;
            }
        }
        if update_history { failures.extend(self.s.request_failed_previews().err()); }
        if scene_changed { self.show_scene(cx); changed = true; }
        while let Some((built, final_answer)) = self.s.nested_worker.as_ref().and_then(DisplayWorker::poll) {
            if built.revision == self.s.nested_builds.revision {
                for (id, result) in built.bodies {
                    if final_answer { self.s.nested_builds.finish(id); }
                    let sketch_frame=result.as_ref().is_ok_and(|m|m.sketch_frame.is_some() && (m.sketch_frame.as_ref()!=self.s.sketch_frames.get(&id) || m.exact))
                        || result.is_err() && self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some());
                    checked.push(id);
                    if let Some(message) = self.s.accept_measure(id, result) { build_errors.push((id, message)); }
                    if sketch_frame { self.refresh_sketches(cx); self.refresh_face_placement(cx,id); }
                }
                // Geometry for this recipe can arrive again while a coordinate is being typed.
                if self.s.shown_hole_face.is_none() { self.queue_missing_hole_fields(cx); }
                changed = true;
            }
        }
        self.announce_edge_input(cx);
        self.take_face_sketch(cx);
        self.take_plane(cx);
        if let Some((revision, answer)) = self.pending_sketch_hint.as_ref().and_then(|(rev, rx)| Some((*rev, rx.try_recv().ok()?))) {
            self.pending_sketch_hint = None;
            if revision == self.s.doc.revision() {
                if let Some(message) = answer { self.ui.label(cx, ids!(status)).set_text(cx, &message); }
            }
        }
        if scene_changed { self.queue_missing_hole_fields(cx); }
        let hole_fields = self.take_hole_fields();
        let hole_worker_stopped = matches!(&hole_fields, Some((_, Err(_))));
        if let Some((id, Ok(Some(face)))) = hole_fields {
            let solid_model::Kind::Hole { at, .. } = self.s.doc.item(id).unwrap().kind else { unreachable!() };
            let uv = self.s.hole_draft.filter(|(hole,rev,_)| *hole == id && *rev == self.s.doc.revision()).map_or_else(||self.s.doc.hole_edge_distances(id).unwrap_or_else(||face.coordinates(at)), |(_,_,uv)| uv);
            for (i, path) in [ids!(param2), ids!(param3)].into_iter().enumerate() {
                self.ui.widget(cx, path).set_visible(cx, true);
                self.show_field(cx, path, Field::Size(i + 2), show_number(uv[i]));
            }
            self.ui.widget(cx, ids!(centre_hole)).set_visible(cx, self.s.doc.hole_edge_distances(id).is_none());
            self.s.shown_hole_face = Some(face);
            self.finish_hole_notice(cx);
        } else if let Some((id, Ok(None))) = hole_fields {
            if self.hole_creation_notice == Some((id, self.s.doc.revision())) {
                self.hole_status_ready(cx, format!("{} created. Face coordinates unavailable", self.s.doc.item(id).unwrap().name));
            }
        } else if let Some((id, Err(_))) = hole_fields {
            let name = &self.s.doc.item(id).unwrap().name;
            let coordinates = "Face coordinates unavailable: the geometry worker stopped";
            if self.hole_creation_notice == Some((id, self.s.doc.revision())) {
                self.hole_creation_notice = None;
                failures.push(format!("{name} created. {coordinates}"));
            } else {
                failures.push(format!("{name}: {coordinates}"));
            }
        }
        if let Some(exit) = self.ui.solid_viewport(cx, ids!(viewport)).take_geometry_worker_failure() {
            let reason = format!("The section and geometry {exit}");
            changed |= self.fail_unprepared_replacements(&reason);
            if !hole_worker_stopped && !edge_worker_stopped { failures.push(reason); }
        }
        if let Some(summary) = self.s.build_failure_status(build_errors) { failures.insert(0, summary); }
        if changed && (restored_support || self.s.repair_view != self.s.selected_repair() ||
            (!failures.is_empty() && self.s.doc.items().len() > combine::EAGER_DEPTH)) {
            self.refresh_document(cx, restored_support || (!failures.is_empty() && self.s.doc.items().len() > combine::EAGER_DEPTH));
        }
        if changed {
            if let Some(prior) = prior_measure.filter(|_| scene_changed) {
                self.refresh_measure_overlay(cx);
                if self.ui.label(cx, ids!(status)).text() == prior && !matches!(self.s.measurement, measurement::Measurement::Empty) {
                    self.status(cx, &self.s.measurement.status());
                }
            }
            // A worker can finish while someone is typing. Update only its read-only outputs.
            self.ui.object_list(cx, ids!(object_list)).set_rows(cx, self.s.tree_rows());
            self.refresh_measure(cx);
            self.refresh_pick_labels(cx);
            self.refresh_part_ready(cx);
            if self.ui.label(cx, ids!(status)).text() == parts::UPDATING_PICK
                && self.s.picks.iter().all(|p| self.s.bodies.get(&p.body).is_some_and(|b| b.current)) {
                self.status(cx, &self.s.picked_status());
            }
        }
        let has_failure = !failures.is_empty();
        for id in checked {
            let notice = self.s.combination_notice(id);
            if let Some(note) = notice {
                let revision = self.s.doc.revision();
                if self.s.last_combination_notices.get(&id).is_none_or(|(rev,text)| *rev != revision || *text != note)
                    && (self.s.doc.can_undo() || self.s.doc.can_redo()) {
                    failures.push(format!("{}: {note}", self.s.doc.item(id).unwrap().name));
                }
                self.s.last_combination_notices.insert(id, (revision,note));
            } else { self.s.last_combination_notices.remove(&id); }
        }
        if has_failure {
            self.build_status(cx, failures.join(" "));
        } else if !failures.is_empty() && self.edit_status.as_ref().is_none_or(|edit| edit.consequence.is_none()) {
            self.show_status(cx, &failures.join(" "));
        }
    }

    fn show_field(&mut self, cx: &mut Cx, path: &[LiveId], field: Field, text: String) {
        self.ui.text_input(cx, path).set_text(cx, &text);
        // Hole coordinates can arrive after their empty fields were shown.
        // Blur and command replies must compare against the latest published value.
        self.s.shown_fields.retain(|(key, _, _)| *key != path[0]);
        self.s.shown_fields.push((path[0], field, text));
    }

    fn refresh_pick_labels(&self, cx: &mut Cx) {
        let s = &self.s;
        let rolled = s.selection.len() == 1 && s.rolled_rows().contains(&s.selection[0]);
        let note = rolled.then(|| history::ROLLED_MEASURE.to_owned()).or_else(|| s.pending_feature_name().map(|name| format!("Building {name}"))).or_else(|| s.picked_note()).or_else(|| s.selection.first().filter(|_| s.selection.len()==1).and_then(|id| s.combination_notice(*id))).unwrap_or_else(|| match s.selection.len() {
            0 => "Nothing selected. Add a shape from the toolbar, or click one to select it.".to_string(),
            1 => String::new(),
            n => format!("{n} objects selected"),
        });
        self.ui.label(cx, ids!(selection_note)).set_text(cx, &note);
        self.ui.view(cx, ids!(note_row)).set_visible(cx, !note.is_empty() || !s.part_owners.is_empty());
        let hint = s.picked_hint().filter(|_| s.part_picking());
        self.ui.label(cx, ids!(hint)).set_text(
            cx,
            hint.as_deref().unwrap_or("Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm"),
        );
    }

    fn refresh_part_ready(&self, cx: &mut Cx) {
        let attached = self.s.editor.as_ref().filter(|e| e.on_picked_face || self.s.doc.sketch_attachment(e.id).is_some());
        self.ui.widget(cx, ids!(part_ready)).set_visible(cx, attached.is_some());
        if let Some(editor) = attached {
            let help = if self.s.part_sketches.get(&editor.id).is_some_and(|p| !p.edges.is_empty()) {
                "Pick a support edge or face"
            } else if self.s.nested_builds.pending.contains(&editor.id) {
                "Checking support edges"
            } else {
                "Part references need an exact support body"
            };
            self.ui.label(cx, ids!(part_ready)).set_text(cx, help);
        }
    }

    fn refresh_panels(&mut self, cx: &mut Cx) {
        let _timer = solid_engine::sketch_trace::span("panel");
        self.ui.object_list(cx, ids!(object_list)).set_rows(cx, self.s.tree_rows());
        self.refresh_selection_panels(cx);
        self.refresh_title(cx);
    }

    fn refresh_selection_panels(&mut self, cx: &mut Cx) {
        let s = &self.s;
        self.ui.object_list(cx, ids!(object_list)).set_selection(cx, &s.tree_selection());
        let sketching = s.editor.is_some();
        self.ui.view(cx, ids!(feature_bar)).set_visible(cx, !sketching);
        self.ui.view(cx, ids!(operation_bar)).set_visible(cx, !sketching);
        self.ui.check_box(cx, ids!(sketch_marks)).set_active(cx, self.s.show_marks, Animate::No);
        self.ui.view(cx, ids!(sketch_bar)).set_visible(cx, sketching);
        self.ui.view(cx, ids!(relation_bar)).set_visible(cx, sketching);
        self.ui.view(cx,ids!(part_sketch_bar)).set_visible(cx, s.editor.as_ref().is_some_and(|e|e.on_picked_face || s.doc.sketch_attachment(e.id).is_some()));
        self.refresh_part_ready(cx);
        // The properties of a single selected item.
        let single = if s.selection.len() == 1 && s.pending_feature_name().is_none() {
            s.doc.item(s.selection[0]).filter(|i| !s.rolled_rows().contains(&i.id)).cloned()
        } else {
            None
        };
        let panel = single.as_ref().map(|item| s.sketch_panel(item.id)).unwrap_or_default();
        for (path, text) in [(ids!(sketch_state), &panel.state), (ids!(sketch_picks), &panel.picked)] {
            self.ui.widget(cx, path).set_visible(cx, !text.is_empty());
            self.ui.label(cx, path).set_text(cx, text);
        }
        self.refresh_constraint_rows(cx, &panel.rows);
        self.refresh_pick_labels(cx);
        self.ui.view(cx, ids!(props)).set_visible(cx, single.is_some());
        self.s.shown_fields.clear();
        let item_id = single.as_ref().map(|item| item.id);
        self.s.hole_draft = self.s.hole_draft.filter(|(id,rev,_)| Some(*id) == item_id && *rev == self.s.doc.revision());
        self.s.props_item = item_id;
        self.queue_missing_hole_fields(cx);
        if let Some(item) = &single {
            let heading = self.s.headings.contains(&item.id);
            if heading {
                self.show_field(cx, ids!(name), Field::PartName, self.s.doc.part_name(item.id).unwrap_or_default());
            } else {
                self.show_field(cx, ids!(name), Field::Name, item.name.clone());
            }
            self.ui
                .label(cx, ids!(size_heading))
                .set_text(cx, &self.s.size_heading(item));
            self.ui
                .label(cx, ids!(position_heading))
                .set_text(cx, &self.s.position_heading(item.id));
            let extrusion = self.s.doc.extrusion_settings(item.id);
            self.ui.widget(cx, ids!(size_heading)).set_visible(cx, !heading);
            let params = if heading { Vec::new() } else if sketching {
                panel.fields
            } else if let Some(settings) = extrusion {
                extrusion_ends::fields(settings)
            } else {
                let mut params = sketch_ui::body_params(&self.s.doc,item);
                if let solid_model::Kind::Hole { at, spec, diameter, .. } = item.kind {
                    let uv = self.s.hole_draft.map(|(_,_,uv)| uv).or_else(||self.s.shown_hole_face.as_ref().map(|f| f.coordinates(at)));
                    let edges=self.s.doc.hole_edge_distances(item.id);
                    let uv=self.s.hole_draft.map(|r|r.2).or(edges).or(uv);
                    for (i,label) in (if edges.is_some(){["Edge 1","Edge 2"]}else{["X","Y"]}).into_iter().enumerate() {
                        params.push((label, uv.map(|v| show_number(v[i])).unwrap_or_default()));
                    }
                    params.extend(finish::hole_spec::fields(spec, diameter));
                }
                if let Some(axis) = features::axis_field(&self.s.doc, &item.kind) { params.push(("Axis", axis)); }
                params
            };
            for path in [ids!(colour_heading), ids!(colour_row)] {
                self.ui.widget(cx, path).set_visible(cx, item.is_body());
            }
            let modifier = !heading && item.kind.is_modifier();
            let repeated = !heading && item.kind.repeatable() && self.s.doc.repeated_by(item.id).is_some();
            self.ui.widget(cx, ids!(use_pick)).set_visible(cx, !heading && (self.s.selected_repair() == Some(item.id) || !sketching && (features::sketch(&self.s.doc,item.id).is_some() || item.reference_plane().is_some())));
            self.ui.widget(cx, ids!(remove_feature)).set_visible(cx, modifier || repeated);
            self.ui.widget(cx, ids!(suppressed)).set_visible(cx, !heading && (modifier || repeated || item.suppressed));
            if modifier || repeated || item.suppressed {
                self.ui.check_box(cx, ids!(suppressed)).set_active(cx, item.suppressed, Animate::No);
            }
            let attachment=self.s.doc.sketch_stock(item.id).filter(|_|self.s.doc.parent_of(item.id).is_none());
            self.ui.widget(cx,ids!(separate_body)).set_visible(cx,attachment.is_some() && !sketching);
            if let Some((_, separate))=attachment { self.ui.check_box(cx,ids!(separate_body)).set_active(cx,separate,Animate::No); }
            let both = self.ui.check_box(cx, ids!(both_sides));
            self.ui
                .widget(cx, ids!(both_sides))
                .set_visible(cx, !heading && (extrusion.is_some() || matches!(item.kind, solid_model::Kind::Extrude { .. })));
            if let Some(settings) = extrusion {
                both.set_active(cx, settings.both, Animate::No);
            } else if let solid_model::Kind::Extrude { both: value, .. } = item.kind {
                both.set_active(cx, value, Animate::No);
            }
            let reversed = self.s.doc.extrusion_reversed(item.id);
            self.ui.widget(cx, ids!(reverse_direction)).set_visible(cx, !heading && reversed.is_some());
            if let Some(reversed) = reversed {
                self.ui.check_box(cx, ids!(reverse_direction)).set_active(cx, reversed, Animate::No);
            }
            let edge_values=self.s.doc.hole_edge_distances(item.id);
            self.ui.button(cx,ids!(from_edges)).set_text(cx,if self.s.edge_hole.is_some(){"Cancel edge picks"}else if edge_values.is_some(){"Use X and Y"}else{"From two edges"});
            self.ui.widget(cx, ids!(centre_slot)).set_visible(cx, !heading && matches!(item.kind, solid_model::Kind::Hole { .. }));
            self.ui.widget(cx, ids!(centre_hole)).set_visible(cx, (self.s.shown_hole_face.is_some() || self.s.selected_repair() == Some(item.id)) && edge_values.is_none());
            self.ui.widget(cx,ids!(rib_flip)).set_visible(cx,!heading && matches!(item.kind,solid_model::Kind::Rib {..}));
            if let solid_model::Kind::Rib {flipped,..} = item.kind { self.ui.check_box(cx,ids!(rib_flip)).set_active(cx,flipped,Animate::No); }
            let whole = item.kind.whole_body().filter(|_| self.s.doc.inputs_of(item.id)[0].kind.repeatable());
            self.ui.widget(cx, ids!(whole_body)).set_visible(cx, !heading && whole.is_some());
            if let Some(value) = whole {
                self.ui.check_box(cx, ids!(whole_body)).set_active(cx, value, Animate::No);
            }
            self.ui.widget(cx, ids!(keep_original))
                .set_visible(cx, !heading && matches!(item.kind, solid_model::Kind::Mirror { .. }));
            if let solid_model::Kind::Mirror { keep, .. } = item.kind {
                self.ui.check_box(cx, ids!(keep_original)).set_active(cx, keep, Animate::No);
            }
            let rows = [
                (ids!(param0_row), ids!(param0_label), ids!(param0)),
                (ids!(param1_row), ids!(param1_label), ids!(param1)),
                (ids!(param2_row), ids!(param2_label), ids!(param2)),
                (ids!(param3_row), ids!(param3_label), ids!(param3)),
                (ids!(param4_row), ids!(param4_label), ids!(param4)),
                (ids!(param5_row), ids!(param5_label), ids!(param5)),
                (ids!(param6_row), ids!(param6_label), ids!(param6)),
                (ids!(param7_row), ids!(param7_label), ids!(param7)),
            ];
            for (i, (row, label, field)) in rows.into_iter().enumerate() {
                self.ui.view(cx, row).set_visible(cx, i < params.len());
                if let Some((caption, value)) = params.get(i) {
                    let ready = !matches!(item.kind, solid_model::Kind::Hole { .. }) || !(2..=3).contains(&i) || self.s.shown_hole_face.is_some() || self.s.selected_repair() == Some(item.id);
                    self.ui.widget(cx, field).set_visible(cx, ready);
                    self.ui.label(cx, label).set_text(cx, caption);
                    if !ready { continue; }
                    let default = if extrusion.is_some() && i == 0 { Field::ExtrusionEnd } else { Field::Size(i) };
                    let target = self.s.editor.as_ref().map_or(default, |e| match e.picked.as_slice() {
                        [dimensions::Pick::Point(p)] => Field::Point(*p, i),
                        [dimensions::Pick::Label(k)] => Field::Dimension(*k),
                        _ => e.picked_outline(&self.s.doc).map_or(Field::Size(i), |key| Field::Outline(key, i)),
                    });
                    if let Some((_,button)) = field_choices::controls().into_iter().find(|(key,_)| *key == field[0]) {
                        self.ui.widget(cx,&[button]).set_visible(cx,field_choices::Choices::for_field(&item.kind,target).is_some());
                    }
                    self.show_field(cx, field, target, value.clone());
                }
            }
            let attached = self.s.doc.sketch_has_support(item.id) || item.reference_plane().is_some();
            for field in [ids!(pos_x),ids!(pos_y),ids!(pos_z),ids!(rot_x),ids!(rot_y),ids!(rot_z)] {
                self.ui.widget(cx,field).set_disabled(cx,attached);
            }
            self.ui.widget(cx, ids!(density_row)).set_visible(cx, item.is_body());
            let source = match &item.kind {
                solid_model::Kind::Combine { inputs, .. } => inputs.first().and_then(|&id| self.s.doc.item(id)),
                _ => None,
            };
            let density_source = self.ui.label(cx, ids!(density_source));
            density_source.set_visible(cx, source.is_some());
            if let Some(base) = source {
                density_source.set_text(cx, &format!("{}'s density. First body: {}", item.name, base.name));
            }
            if item.is_body() {
                self.show_field(cx, ids!(density), Field::Density, show_number(item.density));
            }
            if attached {
                self.refresh_face_placement(cx,item.id);
            } else {
                for (i, field) in [ids!(pos_x), ids!(pos_y), ids!(pos_z)].into_iter().enumerate() {
                    self.show_field(cx, field, Field::Position(i), show_number(item.position[i]));
                }
                for (i, field) in [ids!(rot_x), ids!(rot_y), ids!(rot_z)].into_iter().enumerate() {
                    self.show_field(cx, field, Field::Rotation(i), show_number(item.rotation[i]));
                }
            }
        }
        self.show_driving_field(cx);
        self.finish_hole_notice(cx);
        self.refresh_measure(cx);
        self.ui.redraw(cx);
    }

    fn refresh_face_placement(&mut self, cx: &mut Cx, id: ItemId) {
        if self.s.props_item != Some(id) { return; }
        let Some(item) = self.s.doc.item(id) else { return };
        if !self.s.doc.sketch_has_support(id) && item.reference_plane().is_none() { return; }
        let frame = self.s.plane_frame(id).or_else(|| self.s.doc.base_plane_sketch_frame(id))
            .or_else(|| self.s.sketch_frames.get(&id).copied());
        let (p,r) = frame.map_or((item.position,item.rotation), |f| (f.position,f.rotation));
        for (field,value) in [ids!(pos_x),ids!(pos_y),ids!(pos_z),ids!(rot_x),ids!(rot_y),ids!(rot_z)]
            .into_iter().zip(p.into_iter().chain(r)) {
            self.ui.text_input(cx,field).set_text(cx,&show_number(value));
        }
    }

    fn refresh_title(&self, cx: &mut Cx) {
        let title = title_of(&self.s.path, self.s.is_modified());
        self.ui.window(cx, ids!(main_window)).set_title(cx, &title);
    }

    /// Refresh both read-only measurements from the current selection and build.
    fn refresh_measure(&mut self, cx: &mut Cx) {
        let (readout, mass, body_mass) = self.s.props_item.and_then(|id| self.s.doc.item(id))
            .map(|item| (self.s.measure_readout(item), self.s.mass_note(item), self.s.body_mass(item)))
            .unwrap_or_default();
        let recovered = self.s.props_item.and_then(|id| self.s.history.row(id))
            .is_some_and(|row| row.mesh.is_some());
        let failed = !recovered && self.s.props_item.is_some_and(|id| self.s.failures.contains_key(&id));
        for slot in [ids!(size_note_slot),ids!(mass_note_slot)] {
            self.ui.widget(cx,slot).set_visible(cx,!failed);
        }
        let sizes = self.ui.widget(cx, ids!(measure));
        let state = readout.state_text();
        sizes.set_text(cx, readout.numbers.as_deref().unwrap_or(&state));
        sizes.set_visible(cx, readout.numbers.is_some() || matches!(readout.state, combine::MeasureState::Ready));
        self.ui.label(cx, ids!(build_state)).set_text(cx, self.s.props_item.and_then(|id| self.s.history.row(id))
            .and_then(solid_model::HistoryRow::reason).unwrap_or(&state));
        self.ui.label(cx, ids!(body_mass)).set_text(cx, body_mass.as_deref().unwrap_or_default());
        let note = self.ui.widget(cx, ids!(mass_note));
        note.set_text(cx, mass.as_deref().unwrap_or_default());
        note.set_visible(cx, mass.is_some());
    }

    // Commands.

    fn add(&mut self, cx: &mut Cx, kind: ShapeKind) {
        let bodies = &self.s.bodies;
        let failures = &self.s.failures;
        let result = self.s.doc.add_with_meshes(kind, |doc, id| {
            match bodies.get(&id) {
                Some(body) if body.current || failures.contains_key(&id) => Ok(Some(body.mesh.clone())),
                None if failures.contains_key(&id) => Ok(None),
                _ => Err(format!("Waiting for {} to rebuild before placing a new shape", doc.item(id).unwrap().name)),
            }
        });
        let id = match result {
            Ok(id) => id,
            Err(reason) => { self.status(cx, &reason); return; }
        };
        self.s.added.push(id);
        self.s.selection = vec![id];
        let name = self.s.doc.item(id).map(|i| i.name.clone()).unwrap_or_default();
        self.status(cx, &format!("Added {name}"));
        self.document_changed(cx);
    }

    fn undo(&mut self, cx: &mut Cx) {
        let note = self.s.doc.undo_description();
        let done = self.s.doc.undo();
        if done {
            self.s.selection = self.s.doc.history_selection().to_vec();
            self.s.headings.clone_from(self.s.doc.history_headings());
        }
        let message = if done { note.map_or_else(|| "Undo".into(), |what| format!("Undo {what}")) } else { "Nothing to undo".into() };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    fn redo(&mut self, cx: &mut Cx) {
        let note = self.s.doc.redo_description();
        let done = self.s.doc.redo();
        if done {
            self.s.selection = self.s.doc.history_selection().to_vec();
            self.s.headings.clone_from(self.s.doc.history_headings());
        }
        let message = if done { note.map_or_else(|| "Redo".into(), |what| format!("Redo {what}")) } else { "Nothing to redo".into() };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    fn set_tool(&mut self, cx: &mut Cx, tool: Tool) {
        self.s.choose_tool(tool);
        let message = match tool {
            Tool::Select => "Select: click a body to select it".into(),
            Tool::Move => "Move: drag an arrow, or drag the body over the ground. Alt turns snapping off".into(),
            Tool::Rotate => "Rotate: drag a ring. Alt turns snapping off".into(),
            Tool::Measure => self.s.measurement.status(),
        };
        self.status(cx, &message);
        self.document_changed(cx);
    }

    fn pick_tree_row(&mut self, cx: &mut Cx, id: ItemId, heading: bool, additive: bool, double: bool) {
        if heading {
            self.s.sketch_pick_target = None;
            self.command(cx, Command::PickHeading(id,additive));
            return;
        }
        self.pick_row(cx, id, additive, double);
        if self.s.selection == [id] && self.s.editor.is_none() {
            self.s.lit_feature = Some(id);
            self.refresh_scene_selection(cx);
            if double { self.inspect_feature(cx, id); }
        }
    }

    fn pick_row(&mut self, cx: &mut Cx, id: ItemId, additive: bool, double: bool) {
        self.s.sketch_pick_target = (!additive && !double && (features::sketch(&self.s.doc,id).is_some()
            || self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some()))).then_some(id);
        let edit = double && features::sketch(&self.s.doc, id).is_some();
        self.command(cx, Command::Pick(Some(id), additive && !edit));
        if edit && self.s.editor.is_none() && self.s.selection == [id] {
            self.command(cx, Command::Sketch(SketchCommand::Edit));
        }
    }

    fn pick(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool) {
        self.pick_item(cx,id,additive,false);
    }

    fn pick_item(&mut self, cx: &mut Cx, id: Option<ItemId>, additive: bool, heading: bool) {
        if id.is_some_and(|id| !combine::root_of(&self.s.doc, id).is_some_and(|root| root.visible || !root.is_body())) {
            self.status(cx, "Hidden objects cannot be selected");
            return;
        }
        let finished = if let Some(editor) = &self.s.editor {
            if id == Some(editor.id) {
                return;
            }
            Some(self.s.finish_sketch())
        } else {
            None
        };
        self.s.pick_intent += 1;
        self.s.lit_feature = None;
        let same_row = id.is_some_and(|id| self.s.headings.contains(&id) == heading);
        if !additive { self.s.headings.clear(); }
        if !additive { self.s.part_owners.clear(); self.s.unmapped_view_rows.clear(); }
        else if let Some(id) = id { self.s.part_owners.remove(&id); self.s.unmapped_view_rows.remove(&id); }
        let selection = &mut self.s.selection;
        match (id, additive) {
            (Some(id), true) => {
                if let Some(at) = selection.iter().position(|s| *s == id) {
                    if same_row { selection.remove(at); }
                } else {
                    selection.push(id);
                }
            }
            // A plain click means this object as a whole: picked faces and edges go, also on it.
            (Some(id), false) => {
                *selection = vec![id];
                self.s.picks.clear();
            }
            (None, true) => {}
            (None, false) => selection.clear(),
        }
        if let Some(id) = id {
            if heading && selection.contains(&id) { self.s.headings.insert(id); } else { self.s.headings.remove(&id); }
        }
        let selected = self.s.selection_status();
        let message = finished.as_ref().map_or_else(|| selected.clone(), |message| format!("{message}. {selected}"));
        self.status(cx, &message);
        if let Some(summary) = finished { self.queue_sketch_hint(cx, &summary, &format!(". {selected}")); }
        self.document_changed(cx);
    }

    // Handle drags.

    fn drag_move(&mut self, cx: &mut Cx, delta: [f64; 3]) {
        for start in self.s.drag.iter().flatten() {
            let p = start.position;
            self.s.doc.set_position(start.id, [p[0] + delta[0], p[1] + delta[1], p[2] + delta[2]]);
        }
        self.status(cx, &format!("Move {}, {}, {} mm", show_number(delta[0]), show_number(delta[1]), show_number(delta[2])));
        self.document_changed(cx);
    }

    fn drag_rotate(&mut self, cx: &mut Cx, axis: usize, degrees: f64) {
        self.s.rotate_drag(axis, degrees);
        self.status(cx, &format!("Rotate {} degrees about {}", show_number(degrees), ["X", "Y", "Z"][axis]));
        self.document_changed(cx);
    }

    fn drag_end(&mut self, cx: &mut Cx) {
        self.s.doc.end_group();
        self.s.drag = None;
        self.document_changed(cx);
    }

    // Files.

    fn allow_close(&mut self, cx: &mut Cx, kind: Discard) -> bool {
        // Solid does not end while a file is being written: it says so and closes when
        // the write is confirmed. Asking again ends it at once, a discard like any other
        // that keeps the recovery copy (N-078).
        if self.s.file.as_ref().is_some_and(|f| f.operation == FileOperation::Save) {
            self.clean_close = false;
            if matches!(self.closing, Closing::AfterSave(_)) {
                self.closing = Closing::Now;
                return true;
            }
            self.closing = Closing::AfterSave(kind);
            self.show_status(cx, ""); // the status names the held close while the file is written
            return false;
        }
        if self.s.file.is_none() && self.s.accepts_commands() && cx.key_focus_takes_text() {
            self.commit_fields(cx, None);
        }
        self.clean_close = self.command(cx, Command::Discard(kind));
        self.clean_close
    }

    fn new_document(&mut self, cx: &mut Cx) {
        self.close_save_choices(cx);
        self.switched_working_file(cx, None, false);
        self.s.added.clear();
        self.s.clear_builds();
        self.s.doc = Document::new();
        self.s.path = None;
        self.s.initial_link_target = None;
        self.s.disk_version = None;
        self.s.open_document = None;
        self.s.selection.clear();
        self.ui.solid_viewport(cx, ids!(viewport)).reset_camera(cx, false, false);
        self.status(cx, "New document");
        self.document_changed(cx);
    }

    fn ask_open(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose a document to open");
        self.s.preparing_stl = None;
        self.s.export_destination = None;
        self.s.asked = Some(Asked::Open(self.s.doc.revision()));
        cx.open_select_file_dialog(
            FileDialog::new().set_title("Open a Solid document".into()).add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    fn ask_save(&mut self, cx: &mut Cx) {
        self.status(cx, "Choose where to save the document");
        self.s.preparing_stl = None;
        self.s.export_destination = None;
        self.s.asked = Some(Asked::Save);
        let name = self
            .s
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled.solid".into());
        cx.open_save_file_dialog(
            FileDialog::new()
                .set_title("Save the document".into())
                .set_filename(name)
                .add_filter("Solid document".into(), vec!["solid".into()]),
        );
    }

    fn ask_export(&mut self, cx: &mut Cx, format: export::Format) {
        if self.s.export_destination.is_some() { return; }
        match self.s.prepare_export(format) {
            Ok(()) => self.status(cx, &format!("Preparing {}",format.label())),
            Err(error) => self.status(cx, &error),
        }
    }

    fn show_export_dialog_when_ready(&mut self, cx: &mut Cx) {
        if let Some((_, format)) = self.s.export_destination.as_ref() {
            if let Err(error) = self.s.prepare_export(*format) {
                self.s.export_destination = None;
                self.status(cx, &error);
                return;
            }
        }
        let Some(result) = self.s.prepared_stl() else { return };
        let destination = self.s.export_destination.take();
        match result {
            Ok(stl) => {
                if let Some((checked, _)) = destination {
                    self.start_file(cx, checked.path().to_owned(), FileOperation::Save, move |output| {
                        stl.publish(&checked)?;
                        Ok(FileResult::Exported(stl.success(output)))
                    });
                    return;
                }
                let format = stl.format;
                let label = format.label();
                self.s.asked = Some(Asked::Export(self.s.doc.revision(), stl));
                self.status(cx, &format!("Choose where to export the {label}"));
                cx.open_save_file_dialog(FileDialog::new()
                    .set_title(format!("Export {label}"))
                    .set_filename(export::suggested_name(self.s.path.as_deref(),format))
                    .add_filter(if format==export::Format::Step {"STEP solid"} else {"Binary STL"}.into(), vec![format.extension().into()]));
            }
            Err(error) => self.status(cx, &error),
        }
    }

    fn export_to(&mut self, cx: &mut Cx, path: PathBuf, stl: export::EncodedExport) {
        let document = self.s.path.clone();
        self.start_file(cx, path, FileOperation::Save, move |path| {
            let checked = export::chosen_output(path.to_owned(), document.as_deref(), stl.format)?;
            stl.publish(&checked)?;
            Ok(FileResult::Exported(stl.success(checked.path())))
        });
    }

    fn save(&mut self, cx: &mut Cx) {
        match self.s.path.clone() {
            Some(path) => self.save_to(cx, path),
            None => self.ask_save(cx),
        }
    }

    fn save_to(&mut self, cx: &mut Cx, path: PathBuf) {
        let mode = if self.s.path.as_ref() == Some(&path) && (self.s.disk_version.is_some() || self.s.initial_link_target.is_some()) { WriteMode::Replace } else { WriteMode::CreateNew };
        self.write_document(cx, path, mode, SaveRequest::Ordinary);
    }

    fn open_from(&mut self, cx: &mut Cx, path: PathBuf) {
        self.read_document(cx, path, false, None);
    }

    fn read_document(&mut self, cx: &mut Cx, path: PathBuf, allow_new: bool, approved: Option<PathBuf>) {
        let step_hint = import::step_suffix(&path);
        let registry = disk::Registry::current();
        let current = self.s.open_document.clone();
        let operation = if step_hint { FileOperation::Import } else { FileOperation::Open };
        self.start_file(cx, path, operation, move |path| {
            if allow_new && !step_hint && path.metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                let target = path.is_symlink().then(|| WriteMode::Replace.destination(path)).transpose()
                    .map_err(|error| format!("Could not open \"{}\". {error}", path.display()))?;
                return Ok(FileResult::NewPath(target));
            }
            let resolved = WriteMode::Replace.destination(path).ok();
            let read_path = resolved.as_deref().unwrap_or(path);
            let (version, input) = import::recorded(read_path, path)?;
            let text = version.text()?;
            if import::step_content(path, text) {
                let (doc, omitted) = import::read(path, text)?;
                return Ok(FileResult::Imported(doc, omitted));
            }
            let lease = if let Some(target) = resolved {
                let anyway = approved.as_ref() == Some(&target);
                match disk::claim_opened(&registry, target.clone(), input, current, anyway) {
                    Ok(disk::OpenClaim::Held(lease)) => Some(lease),
                    Ok(disk::OpenClaim::Elsewhere) => return Ok(FileResult::Elsewhere(Elsewhere::Open(target))),
                    Err(_) => None,
                }
            } else { None };
            let doc = Document::from_json(text).map_err(|e| format!("Could not open {}. {e}", path.display()))?;
            Ok(FileResult::Opened(doc, version, lease))
        });
    }

    fn answer_open_elsewhere(&mut self, cx: &mut Cx, open: bool) {
        let Some((path, choice)) = self.s.open_elsewhere.take() else { return };
        self.ui.view(cx, ids!(open_conflict)).set_visible(cx, false);
        self.ui.label(cx, ids!(status)).set_visible(cx, true);
        self.ui.label(cx, ids!(hint)).set_visible(cx, true);
        match (open, choice) {
            (true, Elsewhere::Open(target)) if self.files.as_ref().is_some_and(|f| f.pending_recovery.is_some()) => self.open_recovered(cx, Some(target)),
            (true, Elsewhere::Open(target)) => self.read_document(cx, path, false, Some(target)),
            (true, Elsewhere::SaveAs(mode, version)) =>
                self.write_document(cx, path, mode, SaveRequest::Approved(version)),
            (false, Elsewhere::Open(_)) => {
                if let Some(f) = &mut self.files { f.pending_recovery = None; }
                self.scan_first_files();
                self.status(cx, "Open cancelled");
            }
            (false, Elsewhere::SaveAs(..)) => {
                self.close_prompt = None;
                self.status(cx, "Save cancelled");
            }
        }
        SignalToUI::set_ui_signal();
    }

    fn start_file(&mut self, cx: &mut Cx, path: PathBuf, operation: FileOperation,
        work: impl FnOnce(&std::path::Path) -> Result<FileResult, String> + Send + 'static) {
        if let Some(file) = &self.s.file { self.status(cx, file.operation.message()); return; }
        let target = path.clone();
        let started = solid_worker::spawn_reply(
            std::thread::Builder::new().name("solid-file".into()),
            move || work(&target),
            SignalToUI::set_ui_signal,
        );
        match started {
            Ok(receive) => {
                self.s.file = Some(PendingFile { operation, path, receive });
                self.status(cx, operation.message());
            }
            Err(e) => {
                if operation == FileOperation::Save { self.close_prompt = None; }
                self.status(cx, &format!("Could not start file operation for {}: {e}", path.display()));
            }
        }
    }

    fn note_missing_lease(&mut self, message: &mut String) {
        if self.s.open_document.is_none() && !self.s.lease_warning_shown {
            message.push_str(". Cannot tell whether the file is open in another copy of Solid");
            self.s.lease_warning_shown = true;
        }
    }

    fn acknowledge_file_save(&mut self, path: &std::path::Path, revision: u64,
        version: solid_model::FileVersion, lease: Option<Arc<disk::OpenDocument>>) {
        self.s.doc.acknowledge_save(revision);
        self.s.open_document = lease;
        self.s.disk_version = Some(version);
        self.s.initial_link_target = None;
        self.s.path = Some(path.to_owned());
        self.saved_working_file(path);
    }

    fn finish_file(&mut self, cx: &mut Cx) {
        use std::sync::mpsc::TryRecvError;
        let Some(file) = &self.s.file else { return };
        let result = match file.receive.try_recv() {
            Ok(Ok(result)) => result,
            Ok(Err(exit)) => Err(format!("The file {exit} while working on {}", file.path.display())),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(format!("File operation stopped for {}", file.path.display())),
        };
        let operation = file.operation;
        let path = self.s.file.take().unwrap().path;
        let written = matches!(result, Ok(FileResult::Saved(..) | FileResult::Exported(_)));
        self.apply_file_result(cx, operation, path, result);
        // A quit held for this write: close now that it is confirmed. Anything else
        // (a failure, a decision to make) keeps the window open to say so.
        if let Closing::AfterSave(kind) = std::mem::take(&mut self.closing) {
            if !written {
                let message = self.ui.label(cx, ids!(status)).text();
                self.status(cx, &format!("{message}. Solid did not close"));
            } else if if kind == Discard::Close { self.request_window_close(cx) } else { self.allow_close(cx, kind) } {
                cx.quit();
            }
        }
    }

    fn apply_file_result(&mut self, cx: &mut Cx, operation: FileOperation, path: PathBuf,
        result: Result<FileResult, String>) {
        match result {
            Ok(FileResult::Saved(revision, note, version, lease)) => {
                self.close_save_choices(cx);
                self.acknowledge_file_save(&path, revision, version, lease);
                let mut message = format!("Saved {}", path.display());
                if let Some(note) = note { message.push_str(". "); message.push_str(&note); }
                self.note_missing_lease(&mut message);
                self.status(cx, &message);
                self.refresh_panels(cx);
                self.finish_close_save(cx);
                return;
            }
            Ok(FileResult::ExportDestination(checked, format)) => {
                self.s.export_destination = Some((checked, format));
                self.status(cx, &format!("Preparing {}", format.label()));
                SignalToUI::set_ui_signal();
                return;
            }
            Ok(FileResult::Exported(count)) => {
                self.status(cx, &count);
                return;
            }
            Ok(FileResult::SaveConflict(reason, observed)) => {
                self.close_prompt = None;
                self.s.save_conflict = Some((path, observed));
                self.ui.view(cx, ids!(save_conflict)).set_visible(cx, true);
                self.ui.view(cx, ids!(copy_destination)).set_visible(cx, false);
                self.status(cx, &reason);
                return;
            }
            Ok(FileResult::NewPath(target)) => {
                self.s.initial_link_target = target;
                self.switched_working_file(cx, Some(&path), false);
                self.s.disk_version = None;
                self.s.path = Some(path);
                self.status(cx, "Ready");
            }
            Ok(FileResult::Imported(doc, omitted)) => {
                self.switched_working_file(cx, Some(&path), true);
                self.finish_import(cx, doc, path, omitted);
            }
            Ok(FileResult::Recovered(doc, version, lease, record, original)) => {
                self.close_save_choices(cx);
                self.s.editor = None;
                self.s.doc = doc;
                self.s.disk_version = version;
                self.s.open_document = lease;
                self.accept_recovery(cx, record, original);
            }
            Ok(FileResult::Elsewhere(choice)) => {
                if self.s.doc.items().is_empty() { self.refresh_panels(cx); }
                let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy();
                let shown = name.chars().take(48).collect::<String>();
                let abbreviation = if shown.len() < name.len() { "…" } else { "" };
                let name = format!("{shown}{abbreviation}");
                self.ui.label(cx, ids!(open_conflict_text))
                    .set_text(cx, &format!("{name} is already open in another copy of Solid"));
                let action = match choice { Elsewhere::Open(_) => "Open Anyway", Elsewhere::SaveAs(..) => "Save Anyway" };
                self.ui.button(cx, ids!(open_anyway)).set_text(cx, action);
                self.s.open_elsewhere = Some((path, choice));
                self.ui.label(cx, ids!(status)).set_visible(cx, false);
                self.ui.label(cx, ids!(hint)).set_visible(cx, false);
                self.ui.view(cx, ids!(open_conflict)).set_visible(cx, true);
                self.ui.button(cx, ids!(cancel_open)).set_key_focus(cx);
                return;
            }
            Ok(FileResult::Opened(doc, version, lease)) => {
                self.close_save_choices(cx);
                self.s.open_document = lease;
                self.s.initial_link_target = None;
                self.switched_working_file(cx, Some(&path), true);
                self.s.disk_version = Some(version);
                self.s.editor = None;
                self.s.doc = doc;
                self.s.selection.clear();
                let mut message = format!("Opened {}", path.file_name().unwrap_or(path.as_os_str()).to_string_lossy());
                for note in self.s.doc.unknown_fields().into_iter().chain(self.s.doc.open_notes().iter().map(String::as_str)) {
                    message.push_str(". ");
                    message.push_str(note);
                }
                self.note_missing_lease(&mut message);
                self.status(cx, &message);
                self.s.path = Some(path);
                let frame_bodies = self.s.doc.roots().into_iter().any(|item| item.visible && item.is_body());
                let frame_sketches = !frame_bodies && self.s.doc.roots().iter().any(|item| !item.is_body());
                self.ui.solid_viewport(cx, ids!(viewport)).reset_camera(cx, frame_bodies, frame_sketches);
                // The bodies of the document before are gone, so the view is empty until the
                // new ones are built, and frames them when they arrive.
                self.s.added.clear();
                self.s.clear_builds();
            }
            // The model's message already names the file: "Could not open \"...\". Why."
            Err(e) => {
                if operation == FileOperation::Save { self.close_prompt = None; }
                match operation {
                    FileOperation::Open | FileOperation::Import => self.failed_working_open(cx, &path),
                    FileOperation::Save => self.scan_first_files(),
                }
                self.status(cx, &e);
            }
        }
        self.document_changed(cx);
    }

    // The properties panel.

    /// A field of the panel lost the focus or took Return: applies what it holds.
    fn commit_fields(&mut self, cx: &mut Cx, actions: Option<&Actions>) -> bool {
        let Some(id) = self.s.props_item else {
            return false;
        };
        let mut message = None;
        let mut ended = false;
        let mut cancel_dimension = false;
        for (key, field, ref shown) in self.s.shown_fields.clone() {
            let input = self.ui.text_input(cx, &[key]);
            let exit = if let Some(actions) = actions {
                if input.escaped(actions) {
                    FieldExit::Escape
                } else if let Some((text, _)) = input.returned(actions) {
                    FieldExit::Return(text)
                } else if input.key_focus_lost(actions) {
                    FieldExit::Blur(input.text())
                } else {
                    continue;
                }
            } else if input.text() != *shown {
                // A worker reply or native close can precede focus loss. The panel
                // still names the original item and only rendered fields are here.
                FieldExit::Blur(input.text())
            } else {
                continue;
            };
            ended = true;
            cancel_dimension |= matches!(exit, FieldExit::Escape)
                && matches!(field, Field::Dimension(_));
            if exit.focuses_view() {
                self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            }
            if let Some(status) = exit.finish_displayed(&mut self.s, id, field, shown) {
                message = Some(status);
            }
        }
        if let Some(message) = message {
            self.status(cx, &message);
            self.document_changed(cx);
        }
        if cancel_dimension { self.cancel_dimension_tool(cx); }
        ended
    }

    fn input_interaction(&self, cx: &Cx, event: &Event) -> Option<Interaction> {
        use Interaction::*;
        let target = |activates, hit: &dyn Fn(WidgetRef) -> bool| {
            if activates {
                if let Some(kind) = self.recent_hit(cx, hit) { return Request(kind); }
            }
            [(ids!(recover_open), Request(Discard::Recover)), (ids!(recover_discard), Request(Discard::Backup)),
             (ids!(viewport), Canvas), (ids!(section_on_face), FaceButton),
             (ids!(new_doc), Request(Discard::New)), (ids!(open_doc), Request(Discard::Open)), (ids!(import_step), Request(Discard::Import)), (ids!(reload_file), Request(Discard::Reload))]
                .into_iter().find_map(|(id, input)| hit(self.ui.widget(cx, id)).then_some(input))
                .filter(|input| activates || !matches!(input, Request(_))).unwrap_or(Command)
        };
        let at = |p, primary| target(primary, &|w| w.area().rect(cx).contains(p));
        match event {
            Event::MouseDown(m) => Some(at(m.abs, m.button.is_primary())),
            Event::MouseUp(m) => Some(at(m.abs, m.button.is_primary())),
            Event::TouchUpdate(t) => t.touches.iter().find(|p| matches!(p.state, TouchState::Start | TouchState::Stop))
                .map(|p| at(p.abs, true)),
            Event::A11yAction(a) => Some(target(a.action == a11y_tree::Actions::PRESS,
                &|w| w.widget_uid().0 == cx.a11y.action_owner(a.node).uid())),
            Event::KeyDown(k) if k.key_code == KeyCode::Escape => Some(Escape),
            Event::KeyDown(k) if k.key_code == KeyCode::KeyQ && k.modifiers.logo => Some(Request(Discard::Quit)),
            Event::KeyDown(k) => Some(shortcut(k.key_code, k.modifiers, cx.key_focus_takes_text()).map_or(Key, Into::into)),
            Event::TextInput(_) => Some(Key),
            Event::Scroll(_) => Some(Command),
            Event::MacosMenuCommand(id) if *id == live_id!(quit) => Some(Request(Discard::Quit)),
            Event::MacosMenuCommand(_) => Some(Command),
            _ => None,
        }
    }

    fn command(&mut self, cx: &mut Cx, command: Command) -> bool {
        if !matches!(command, Command::Fit | Command::View(_) | Command::Display(_) | Command::Perspective) {
            self.cancel_mirror_pick(cx);
        }
        // A command may race the signal from a worker that just died.
        let failures = if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.s.take_command_worker_failures()
        } else {
            Vec::new()
        };
        if self.inspector.is_some() {
            self.inspector = None;
            self.refresh_measure_overlay(cx);
            self.ui.solid_viewport(cx, ids!(viewport)).set_label_picking(false);
            self.ui.widget(cx, ids!(driving_row)).set_visible(cx, false);
        }
        self.pending_face_sketch=None;
        self.pending_plane=None;
        if self.s.begin_interaction(command.into()) { self.sync_section(cx); }
        let handled = self.execute_command(cx, command);
        if !failures.is_empty() {
            self.build_status(cx, failures.join(" "));
        }
        handled
    }

    // A reply may resume the command that initiated it without starting a new interaction.
    fn execute_command(&mut self, cx: &mut Cx, command: Command) -> bool {
        let command = match command {
            Command::Tool(Tool::Select) if self.s.editor.is_some() => Command::Sketch(SketchCommand::Tool(SketchTool::Pick)),
            other => other,
        };
        if let Some(message) = self.s.file_refusal(command) {
            self.status(cx, message);
            return false;
        }
        self.waiting_for_field = None;
        if self.s.blocks_in_sketch(command) {
            self.status(cx, "Finish the sketch first");
            return false;
        }
        if !self.s.command_allowed(command) {
            if self.s.drag.is_some() && matches!(command, Command::Combine(_) | Command::ExportStl | Command::ExportStep) {
                self.status(cx, "Release the handle to use this command");
            }
            if let (None, Command::Discard(kind)) = (&self.s.drag, command) {
                let what = match kind {
                    Discard::Backup => { self.status(cx, "Click Discard again to delete the recovery copy"); return false; }
                    Discard::Recover => "Click Open Recovered",
                    Discard::Recent(_) => "Click the recent document",
                    Discard::New => "Click New",
                    Discard::Open => "Click Open",
                    Discard::Import => "Click Import STEP",
                    Discard::Reload => "Click Reload",
                    Discard::Close | Discard::Quit => "Close",
                };
                self.status(cx, &format!("This document has unsaved changes. {what} again to discard them"));
            }
            return false;
        }
        let allocations = match command {
            Command::Sketch(SketchCommand::Feature(Feature::Cut)) => 2,
            Command::Sketch(SketchCommand::Feature(Feature::Extrude)) if self.s.selection.len() == 2 => 2,
            Command::Add(_) | Command::Combine(_) | Command::Finish(_) | Command::Pattern(_) | Command::Plane
            | Command::Sketch(SketchCommand::New(_) | SketchCommand::Feature(_) | SketchCommand::Sections(_)) => 1,
            _ => 0,
        };
        if allocations > self.s.doc.remaining_item_ids() {
            self.status(cx, "There are not enough item ids for this edit");
            return false;
        }
        if matches!(command, Command::Finish(_) | Command::UsePick | Command::Pattern(_) | Command::Plane |
            Command::Sketch(SketchCommand::Sections(_) | SketchCommand::Feature(_))) {
            self.commit_fields(cx, None);
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
        }
        match command {
            Command::Plane => self.start_plane(cx, None),
            Command::Finish(tool) => {
                let message = if tool == Finish::SketchOnFace {
                    if let Some(plane) = self.s.selected_plane() { self.start_plane_sketch(cx, plane); }
                    else { self.start_face_sketch(cx,None); }
                    return true;
                } else {
                    self.s.pending_pattern = None;
                    match self.s.modifier_job(tool) {
                        Ok(job) => {
                            match ensure_build_worker(&mut self.s.modifier_worker) {
                                Ok(()) => {
                                    self.s.modifier_worker.as_ref().unwrap().submit(job);
                                    format!("Building {tool:?}")
                                }
                                Err(reason) => { self.s.pending_modifier = None; reason }
                            }
                        }
                        Err(reason) => reason,
                    }
                };
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Pattern(tool) => {
                let message = self.s.start_pattern(tool);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Sketch(action) => self.sketch_command(cx, action),
            Command::Discard(Discard::Backup) => self.discard_offer(cx),
            Command::Discard(Discard::Recover) => self.open_recovered(cx, None),
            Command::Discard(Discard::Recent(index)) => self.open_recent(cx, index),
            Command::Discard(Discard::New) => self.new_document(cx),
            Command::Discard(Discard::Open) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.open_from(cx, path),
                _ => self.ask_open(cx),
            },
            Command::Discard(Discard::Import) => match self.s.asked.take() {
                Some(Asked::OpenSelected(path)) => self.import_from(cx, path),
                _=>self.ask_import(cx),
            },
            Command::Discard(Discard::Reload) => {
                if let Some((path, observed)) = &self.s.save_conflict {
                    let approved = observed.as_ref().ok().map(|file| file.target.clone());
                    self.read_document(cx, path.clone(), false, approved);
                }
            }
            Command::Discard(Discard::Close | Discard::Quit) => {}
            Command::Save => self.save(cx),
            Command::SaveAs => self.ask_save(cx),
            Command::ExportStl => self.ask_export(cx, export::Format::Stl),
            Command::ExportStep => self.ask_export(cx, export::Format::Step),
            Command::Undo => self.undo(cx),
            Command::Redo => self.redo(cx),
            Command::Add(kind) => self.add(cx, kind),
            Command::Tool(tool) => self.set_tool(cx, tool),
            Command::Combine(mode) => {
                let message = self.s.combine_selected(mode);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Suppress(value) => {
                let message = self.s.suppress_selected(value);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::UsePick => {
                if let Some(plane) = self.s.selected_plane() {
                    self.start_plane(cx, Some(plane)); return true;
                }
                if let [id]=self.s.selection[..] {
                    if features::sketch(&self.s.doc,id).is_some() {
                        self.s.sketch_pick_target=Some(id);
                        if self.s.picks.is_empty() { self.status(cx,"Pick a flat face, then press Use Pick"); }
                        else { self.start_face_sketch(cx,Some(id)); }
                        return true;
                    }
                }
                if let [id] = self.s.selection[..] {
                    if self.s.doc.parent_of(id).is_some() && self.s.repair_view != Some(id)
                        && self.s.doc.item(id).is_some_and(|i|i.suppressed) {
                        self.s.repair_view = Some(id);
                        self.s.tool = Tool::Select;
                        self.s.picks.clear();
                        self.document_changed(cx);
                        self.status(cx,"Pick the replacement on this input, then press Use Pick");
                        return true;
                    }
                }
                self.s.pending_pattern = None;
                let result = match self.s.repick_job() {
                    Ok(job) => {
                        match ensure_build_worker(&mut self.s.modifier_worker) {
                            Ok(()) => {
                                self.s.modifier_worker.as_ref().unwrap().submit(job);
                                "Checking replacement pick".into()
                            }
                            Err(reason) => { self.s.pending_modifier = None; reason }
                        }
                    }
                    Err(reason) => reason,
                };
                self.status(cx,&result);
                self.document_changed(cx);
            }
            Command::RollBack | Command::RollForward => {
                let text = if matches!(command, Command::RollBack) { self.s.roll_back() } else { self.s.roll_forward() };
                self.status(cx, &text);
                self.document_changed(cx);
            }
            Command::RemoveFeature => {
                let message = self.s.remove_feature();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Duplicate => {
                let message = self.s.duplicate_selection();
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Delete | Command::DeletePart if self.s.editor.is_some() => self.drawing_effect(cx, Effect::Delete),
            Command::Delete | Command::DeletePart => {
                let message = if matches!(command, Command::DeletePart) { self.s.delete_whole_parts() } else { self.s.delete_selection() };
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::SelectAll => {
                self.s.select_all();
                self.status(cx, &self.s.selection_status());
                self.document_changed(cx);
            }
            Command::Visibility(id, visible) => {
                let message = self.s.set_visible(id, visible);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Colour(id, colour) => {
                let message = self.s.set_colour(id, colour);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::PickHeading(id, additive) => self.pick_item(cx,Some(id),additive,true),
            Command::Pick(id, additive) => {
                if id.is_none() {
                    self.s.picks.clear();
                }
                self.pick(cx, id, additive);
            }
            Command::Part(hit, additive) => {
                let message = self.s.pick_part(hit, additive);
                self.status(cx, &message);
                self.document_changed(cx);
            }
            Command::Section => self.toggle_section(cx),
            Command::Display(mode) => self.set_display(cx, mode),
            Command::Perspective => {
                let on = self.ui.solid_viewport(cx, ids!(viewport)).toggle_perspective(cx);
                self.sync_perspective(cx);
                let message = match (self.s.editor.is_some(), on) {
                    (false, true) => "Perspective view",
                    (false, false) => "Parallel view",
                    (true, true) => "Model view will be perspective",
                    (true, false) => "Model view will be parallel",
                };
                self.view_status(cx, message);
            }
            Command::Fit => {
                self.ui.solid_viewport(cx, ids!(viewport)).fit(cx);
                self.view_status(cx, "Fit to view");
            }
            Command::View(view) => {
                self.ui.solid_viewport(cx, ids!(viewport)).standard_view(cx, view);
                self.view_status(cx, &format!("{view:?} view"));
            }
        }
        true
    }
}

impl MatchEvent for App {
    fn handle_startup(&mut self, cx: &mut Cx) {
        self.start_working_files(cx);
        self.s.worker = Some(display_worker());
        // A path on the command line: open it, or start a new document that saves there.
        let path = launch_path(std::env::args_os().skip(1));
        match path {
            Some(path) => self.read_document(cx, path, true, None),
            None => { self.scan_first_files(); self.document_changed(cx); }
        }
    }

    fn handle_signal(&mut self, cx: &mut Cx) {
        self.finish_file(cx);
        // Keep the original document stable until the pending open is answered.
        if self.s.file.is_none() && self.s.open_elsewhere.is_none() {
            self.take_built(cx);
            self.show_export_dialog_when_ready(cx);
        }
        self.file_notifications(cx);
    }

    fn handle_shutdown(&mut self, _cx: &mut Cx) {
        // Shutdown is the final notification, after the event loop has decided to exit.
        // A writer needs no UI callbacks to finish the sync and rename.
        let mut discard = self.clean_close || !self.s.is_modified();
        if let Some(file) = self.s.file.take() {
            // A pending picker, conflicting destination or lost worker reply has
            // not replaced this document. Preserve its checkpoint at shutdown.
            discard = false;
            if file.operation == FileOperation::Save && self.closing == Closing::Now {
                eprintln!("Closed without waiting for {}; the recovery copy is kept", file.path.display());
            } else if file.operation == FileOperation::Save {
                // The wait ends on a fact, not on a clock (N-078): the write is confirmed,
                // or the writer has ended (a panic or a disconnection is a reply too).
                match file.receive.recv() {
                    Ok(Ok(Ok(FileResult::Saved(revision, _, version, lease)))) => {
                        self.acknowledge_file_save(&file.path, revision, version, lease);
                        discard = !self.s.is_modified();
                    }
                    Ok(Ok(Ok(_))) => {}
                    Ok(Ok(Err(reason))) => eprintln!("{reason}"),
                    Ok(Err(exit)) => eprintln!("The file {exit} while working on {}", file.path.display()),
                    Err(_) => eprintln!("The file worker ended without a result for {}", file.path.display()),
                }
            }
        }
        self.finish_working_files(discard, self.closing != Closing::Now);
    }

    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.close_prompt_actions(cx, actions) { return; }
        if self.take_menu_command(cx, actions) || self.choice_clicked(cx, actions) { return; }
        if self.s.open_elsewhere.is_some() {
            if self.ui.button(cx, ids!(open_anyway)).clicked(actions) {
                self.answer_open_elsewhere(cx, true);
            } else if self.ui.button(cx, ids!(cancel_open)).clicked(actions) {
                self.answer_open_elsewhere(cx, false);
            }
            return;
        }
        if self.handle_save_choices(cx, actions) { return; }
        // Fields first: a click elsewhere takes the focus from a field in the same batch, and
        // its value belongs to the item that was selected before the click.
        if self.s.file.is_none() && self.s.accepts_commands() {
            let revision = self.s.doc.revision();
            if self.commit_fields(cx, Some(actions)) {
                if let Some((command, original, selection)) = self.waiting_for_field.take() {
                    if original == revision && selection == self.s.selection { self.execute_command(cx, command); }
                }
            }
            self.size_action(cx, actions);
        }
        if self.mirror_choice_actions(cx, actions) { return; }
        if self.working_actions(cx, actions) { return; }
        self.section_actions(cx, actions);

        let clicked = |ui: &WidgetRef, cx: &mut Cx, id: &[LiveId]| ui.button(cx, id).clicked(actions);
        self.display_actions(cx, actions);

        use dimensions::Command as Relation;
        for (id, relation) in [
            (ids!(sketch_midpoint), Relation::Midpoint),
            (ids!(sketch_horizontal), Relation::Horizontal),
            (ids!(sketch_vertical), Relation::Vertical),
            (ids!(sketch_coincident), Relation::Coincident),
            (ids!(sketch_parallel), Relation::Parallel),
            (ids!(sketch_perpendicular), Relation::Perpendicular),
            (ids!(sketch_tangent), Relation::Tangent),
            (ids!(sketch_equal), Relation::Equal),
            (ids!(sketch_fix), Relation::Fix),
            (ids!(sketch_dimension), Relation::Dimension),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, Command::Sketch(SketchCommand::Constrain(relation)));
            }
        }
        for (id, command) in [
            (ids!(convert), Command::Sketch(SketchCommand::Part(part_sketch::Action::Convert))),
            (ids!(replace_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Replace))),
            (ids!(release_edge), Command::Sketch(SketchCommand::Part(part_sketch::Action::Release))),
            (ids!(sketch_front), Command::Sketch(SketchCommand::New(Plane::Xy))),
            (ids!(sketch_top), Command::Sketch(SketchCommand::New(Plane::Xz))),
            (ids!(sketch_right), Command::Sketch(SketchCommand::New(Plane::Yz))),
            (ids!(sketch_on_face), Command::Finish(Finish::SketchOnFace)),
            (ids!(fillet), Command::Finish(Finish::Fillet)),
            (ids!(chamfer), Command::Finish(Finish::Chamfer)),
            (ids!(shell), Command::Finish(Finish::Shell)),
            (ids!(hole), Command::Finish(Finish::Hole)),
            (ids!(linear_pattern), Command::Pattern(patterns::PatternTool::Linear)),
            (ids!(circular_pattern), Command::Pattern(patterns::PatternTool::Circular)),
            (ids!(mirror), Command::Pattern(patterns::PatternTool::Mirror)),
            (ids!(roll_back), Command::RollBack),
            (ids!(roll_forward), Command::RollForward),
            (ids!(add_plane), Command::Plane),
            (ids!(remove_feature), Command::RemoveFeature),
            (ids!(use_pick), Command::UsePick),
            (ids!(edit_sketch), Command::Sketch(SketchCommand::Edit)),
            (ids!(finish_sketch), Command::Sketch(SketchCommand::Finish)),
            (ids!(sketch_line), Command::Sketch(SketchCommand::Tool(SketchTool::Line))),
            (ids!(sketch_circle), Command::Sketch(SketchCommand::Tool(SketchTool::Circle))),
            (ids!(sketch_arc), Command::Sketch(SketchCommand::Arc)),
            (ids!(sketch_centreline), Command::Sketch(SketchCommand::Tool(SketchTool::Centreline))),
            (ids!(sketch_path), Command::Sketch(SketchCommand::Tool(SketchTool::Path))),
            (ids!(sketch_slot), Command::Sketch(SketchCommand::Tool(SketchTool::Slot))),
            (ids!(sketch_mirror), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Mirror))),
            (ids!(sketch_row), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Row))),
            (ids!(sketch_ring), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Ring))),
            (ids!(sketch_offset), Command::Sketch(SketchCommand::Copy(sketch_copies::CopyTool::Offset))),
            (ids!(sketch_fillet), Command::Sketch(SketchCommand::Fillet)),
            (ids!(sketch_trim), Command::Sketch(SketchCommand::Tool(SketchTool::Trim))),
            (ids!(sketch_centre_rect), Command::Sketch(SketchCommand::Tool(SketchTool::CentreRectangle))),
            (ids!(sketch_rectangle), Command::Sketch(SketchCommand::Tool(SketchTool::Rectangle))),
            (ids!(sketch_pick), Command::Sketch(SketchCommand::Tool(SketchTool::Pick))),
            (ids!(extrude), Command::Sketch(SketchCommand::Feature(Feature::Extrude))),
            (ids!(extrude_cut), Command::Sketch(SketchCommand::Feature(Feature::Cut))),
            (ids!(sweep), Command::Sketch(SketchCommand::Sections(sections::Sections::Sweep))),
            (ids!(rib), Command::Sketch(SketchCommand::Sections(sections::Sections::Rib))),
            (ids!(loft), Command::Sketch(SketchCommand::Sections(sections::Sections::Loft))),
            (ids!(revolve), Command::Sketch(SketchCommand::Feature(Feature::Revolve))),
            (ids!(new_doc), Command::Discard(Discard::New)),
            (ids!(open_doc), Command::Discard(Discard::Open)),
            (ids!(import_step), Command::Discard(Discard::Import)),
            (ids!(save_doc), Command::Save),
            (ids!(save_as), Command::SaveAs),
            (ids!(export_stl), Command::ExportStl),
            (ids!(export_step), Command::ExportStep),
            (ids!(undo), Command::Undo),
            (ids!(redo), Command::Redo),
            (ids!(duplicate), Command::Duplicate),

            (ids!(view_fit), Command::Fit),
            (ids!(add_box), Command::Add(ShapeKind::Box)),
            (ids!(add_cylinder), Command::Add(ShapeKind::Cylinder)),
            (ids!(add_sphere), Command::Add(ShapeKind::Sphere)),
            (ids!(add_cone), Command::Add(ShapeKind::Cone)),
            (ids!(add_torus), Command::Add(ShapeKind::Torus)),
            (ids!(combine_union), Command::Combine(CombineMode::Union)),
            (ids!(combine_cut), Command::Combine(CombineMode::Cut)),
            (ids!(combine_intersect), Command::Combine(CombineMode::Intersect)),
            (ids!(tool_select), Command::Tool(Tool::Select)),
            (ids!(tool_move), Command::Tool(Tool::Move)),
            (ids!(tool_rotate), Command::Tool(Tool::Rotate)),
            (ids!(tool_measure), Command::Tool(Tool::Measure)),
            (ids!(view_front), Command::View(StandardView::Front)),
            (ids!(view_back), Command::View(StandardView::Back)),
            (ids!(view_top), Command::View(StandardView::Top)),
            (ids!(view_bottom), Command::View(StandardView::Bottom)),
            (ids!(view_right), Command::View(StandardView::Right)),
            (ids!(view_left), Command::View(StandardView::Left)),
            (ids!(view_iso), Command::View(StandardView::Isometric)),
            (ids!(perspective), Command::Perspective),
            (ids!(section_toggle), Command::Section),
        ] {
            if clicked(&self.ui, cx, id) {
                self.command(cx, command);
            }
        }

        if let Some(keys) = self.ui.button(cx, ids!(delete)).clicked_modifiers(actions) {
            self.command(cx, if keys.shift { Command::DeletePart } else { Command::Delete });
        }

        if self.s.file.is_some() {
            if actions.iter().any(|a| a.downcast_ref::<FileDialogAction>().is_some()) { self.s.asked = None; }
            return;
        }
        if self.s.accepts_commands() {
            let mut clicked = None;
            self.ui.widget(cx, ids!(constraint_rows)).children(&mut |id, row| {
                if let Some(keys) = row.as_button().clicked_modifiers(actions) {
                    clicked = Some((id.0, keys.shift));
                }
            });
            if let Some((id, shift)) = clicked {
                self.pick_label(cx, id, shift, None);
            }
        }

        let viewport = self.ui.solid_viewport(cx, ids!(viewport));
        let mut events = viewport.actions(actions).into_iter().peekable();
        while let Some(action) = events.next() {
            match action {
                ViewportAction::Pick { .. } | ViewportAction::PickSurface { .. }
                    if self.s.waiting_for_repair_input() => {
                        let reason = self.s.repair_inputs().into_iter().find_map(|id|self.s.missing_input_notice(id));
                        self.status(cx, reason.as_deref().unwrap_or("The repair input is still building. Pick it when it appears."));
                    }
                ViewportAction::PickPart {body,part,point,normal,additive} => {
                    self.accept_pointer_part(cx,PickedPart {body,part,point,normal},additive);
                }
                ViewportAction::Pick{..} if self.s.edge_hole.is_some()=>{}
                ViewportAction::Pick { id, .. } if self.s.section_face_pending() => {
                    if id.is_some_and(|id| self.s.doc.item(id).is_some_and(|i| i.reference_plane().is_some())) {
                        self.choose_section_reference(cx, id.unwrap());
                    } else if !matches!(events.peek(), Some(ViewportAction::PickPart { .. })) {
                        self.choose_section_face(cx, None);
                    }
                }
                // A part pick, from the view or from Select Other, goes through accept_pointer_part.
                ViewportAction::Pick { id, .. } if self.s.mirror_waiting() => {
                    if !id.is_some_and(|id| self.mirror_reference(cx, id)) &&
                        !matches!(events.peek(), Some(ViewportAction::PickPart { .. })) {
                        self.mirror_pick_prompt(cx);
                    }
                }
                ViewportAction::Inspect(hit) => {
                    let hit = PickedPart { body: hit.body, part: hit.part, point: hit.point, normal: hit.normal };
                    if let Some(owner) = self.s.picked_delete_row(&hit) {
                        if self.s.doc.item(owner).is_some_and(|i| matches!(i.kind, solid_model::Kind::Imported(_))) {
                            if let Some(root) = combine::root_of(&self.s.doc, owner) {
                                self.pick_tree_row(cx, root.id, true, false, false);
                            }
                            self.status(cx, "The imported stock's dimensions come from its STEP file");
                        } else {
                            self.pick_tree_row(cx, owner, false, false, true);
                        }
                    } else {
                        self.status(cx, "Select a feature in the tree to see its dimensions");
                    }
                }
                ViewportAction::Context { at, body, hit } => {
                    let target = match hit {
                        Some(p) => tree_menu::Target::Part(PickedPart { body:p.body, part:p.part, point:p.point, normal:p.normal }),
                        None => body.map_or(tree_menu::Target::Space, tree_menu::Target::ViewBody),
                    };
                    self.open_tree_menu(cx, at, target);
                }
                ViewportAction::SectionDragBegin => self.s.section.begin_drag(),
                ViewportAction::SectionMoved { by } => self.move_section(cx, by),
                ViewportAction::PickSurface { body, point, cap } if self.s.measuring() => {
                    self.measure_surface_click(cx, measurement::Hit { body, point, part: None }, cap);
                }
                ViewportAction::Pick { .. } if self.s.measuring() => {}
                // A part hit follows the legacy body hit from the same click, even on a silhouette.
                ViewportAction::Pick { .. } if matches!(events.peek(), Some(ViewportAction::PickPart { .. })) => {}
                ViewportAction::Pick { id: None, additive } if self.s.part_picking() => {
                    self.command(cx, Command::Part(None, additive));
                }
                ViewportAction::Pick { id, additive } => {
                    if self.command(cx, Command::Pick(id, additive)) && self.s.part_picking() {
                        if let Some(row) = id.filter(|id| self.s.selection.contains(id)) {
                            self.s.unmapped_view_rows.insert(row);
                        }
                    }
                }
                ViewportAction::DragBegin => { self.s.drag_begin(); self.s.sync_build_drag(); }
                ViewportAction::MoveBy { delta } => self.drag_move(cx, delta),
                ViewportAction::RotateBy { axis, degrees } => self.drag_rotate(cx, axis, degrees),
                ViewportAction::DragEnd => self.drag_end(cx),
                ViewportAction::Navigated(message) => {
                    self.view_status(cx, message);
                }
                ViewportAction::SketchPick { at, label, additive } => {
                    if self.s.editor.as_ref().is_some_and(|e| e.drawing.tool == SketchTool::Dimension) {
                        self.dimension_at(cx, at, additive);
                        continue;
                    }
                    let hit = |g: &solid_engine::SketchGeometry| dimensions::hit_projected(g, at, |p| viewport.project_sketch_point(p));
                    let replacement = self.s.editor.as_ref().is_some_and(|e| e.choosing_reference)
                        .then(|| viewport.sketch_plane_hit(at).and_then(|(p,r)| self.s.choose_reference_at(p,r))).flatten();
                    let message = if let Some(message) = replacement { message } else if let Some(label) = label {
                        self.s.pick_label_with(label as u32, additive, hit).unwrap_or_else(str::to_owned)
                    } else {
                        let pick = self.s.editor.as_ref().and_then(|e| self.s.pick_geometry(e.id)).and_then(|g| hit(&g));
                        let datum = self.s.editor.as_ref().and_then(|_| {
                            dimensions::hit_datum(at, 8., |p| viewport.project_sketch_point(p))
                        });
                        pick.is_none().then(|| viewport.sketch_plane_hit(at).and_then(|(p, r)| {
                            self.s.pick_source_at(p, r, additive, datum.is_none())
                        })).flatten().unwrap_or_else(|| self.s.select_sketch(pick.or(datum), additive))
                    };
                    self.status(cx, &message);
                    self.document_changed(cx);
                }
                ViewportAction::SketchClick {
                    point, reach, additive, snap,
                } => {
                    if let Some(e) = &mut self.s.editor {
                        if e.drawing.tool == SketchTool::Pick {
                            let click = viewport.unsnapped_sketch_pointer().unwrap_or(point);
                            let message = self.s.pick_sketch_at(click, reach, additive);
                            self.status(cx, &message);
                            self.document_changed(cx);
                            continue;
                        }
                        let free = snap == solid_viewport::Snap::Free;
                        let existing = match snap {
                            solid_viewport::Snap::Point(i) => features::sketch(&self.s.doc, e.id)
                                .and_then(|sk| sk.points.iter().filter(|(id, _)| !sk.is_datum_point(*id)).nth(i)).map(|(id, _)| *id),
                            _ => None,
                        };
                        let point = if e.drawing.tool == SketchTool::Trim { viewport.unsnapped_sketch_pointer().unwrap_or(point) } else { point };
                        let at_origin = matches!(snap, solid_viewport::Snap::Point(_)) && point == [0.; 2];
                        if e.drawing.tool != SketchTool::Trim && !free && !at_origin && existing.is_none() && self.s.doc.sketch_attachment(e.id).is_some()
                            && self.s.part_sketches.get(&e.id).is_none_or(|s|s.edges.is_empty())
                            && self.s.nested_builds.pending.contains(&e.id) {
                            self.status(cx, "Finding support edges. Click again when ready, or hold Alt to draw freely.");
                            continue;
                        }
                        let source=if e.drawing.tool == SketchTool::Trim || free || at_origin || existing.is_some() {None} else {
                            self.s.part_sketches.get(&e.id).and_then(|s|s.snap(viewport.unsnapped_sketch_pointer().unwrap_or(point),reach))
                        };
                        let placement=sketch_tools::Placement {point:existing,free};
                        let effect=if let Some(source)=source {e.drawing.place_on_part(source,reach,placement)} else {e.drawing.place(point,reach,placement)};
                        self.drawing_effect(cx, effect);
                    }
                }
                ViewportAction::SketchHover { point,snap,reach } => {
                    let target=self.s.editor.as_ref().and_then(|e|self.s.part_sketches.get(&e.id))
                        .filter(|_| snap != solid_viewport::Snap::Free && !(matches!(snap, solid_viewport::Snap::Point(_)) && point == [0.; 2]))
                        .and_then(|s|s.snap(viewport.unsnapped_sketch_pointer().unwrap_or(point),reach));
                    self.hover_sketch(cx,target.as_ref().map_or(point,|s|s.at));
                },
                ViewportAction::LabelClick { id, additive, plane_hit } => self.pick_label(cx, id, additive, plane_hit),
                ViewportAction::SketchDragBegin { index } => { self.s.begin_point_drag(index); self.s.sync_build_drag(); }
                ViewportAction::SketchDrag { point, .. } => {
                    if let Some(message) = self.s.preview_point_drag(point) {
                        self.status(cx, &message);
                        self.refresh_edited_sketch(cx);
                        self.update_snap_points(cx);
                    }
                }
                ViewportAction::SketchDragEnd => {
                    let message = self.s.end_point_drag();
                    self.s.sync_build_drag();
                    if let Some(message) = message {
                        self.status(cx, &message);
                        self.document_changed(cx);
                    }
                }
                ViewportAction::None | ViewportAction::PickSurface { .. } => {}
            }
        }

        if !self.s.accepts_commands() {
            return;
        }

        // A name button or a tap on the rest of a row selects it. The checkbox only toggles visibility.
        let object_list = self.ui.object_list(cx, ids!(object_list));
        let list = object_list.portal_list(cx, ids!(list));
        for action in list.item_actions(actions) {
            if let PortalListAction::ItemContextMenu { item_id, abs } = action {
                if let Some((id,heading)) = object_list.target(item_id) { self.open_tree_menu(cx,abs,tree_menu::Target::Row(id,heading)); }
            }
            if let PortalListAction::ItemClicked { item_id: Some(index), modifiers, taps, .. } = action {
                if let Some((id, heading)) = object_list.target(index) {
                    self.pick_tree_row(cx, id, heading, modifiers.shift, taps == 2);
                }
            }
        }
        for (index, row) in list.items_with_actions(actions) {
            let Some((id, heading)) = object_list.target(index) else {
                continue;
            };
            if let Some(modifiers) = row.button(cx, ids!(name)).clicked_modifiers(actions) {
                if !self.mirror_reference(cx, id) {
                    self.cancel_mirror_pick(cx);
                    self.pick_tree_row(cx, id, heading, modifiers.shift, object_list.name_double_clicked(id));
                }
            }
            if let Some(visible) = row.check_box(cx, ids!(shown)).changed(actions) {
                self.command(cx, Command::Visibility(id, visible));
            }
        }

        if let Some(show) = self.ui.check_box(cx, ids!(sketch_marks)).changed(actions) {
            self.s.show_marks = show;
            self.ui.check_box(cx, ids!(sketch_marks)).set_active(cx, show, Animate::No);
            self.refresh_edited_sketch(cx);
        }
        if let Some(value) = self.ui.check_box(cx, ids!(suppressed)).changed(actions) {
            self.command(cx, Command::Suppress(value));
        }
        if let (Some(id),Some(separate))=(self.s.props_item,self.ui.check_box(cx,ids!(separate_body)).changed(actions)) {
            self.s.doc.set_separate_body(id,separate);
            self.document_changed(cx);
        }
        if let Some(both) = self.ui.check_box(cx, ids!(both_sides)).changed(actions) {
            if let Some(item) = self.s.props_item.and_then(|id| self.s.doc.item(id)) {
                let tool = match item.kind {
                    solid_model::Kind::Extrude { height, .. } => Some((item.id, height)),
                    _ => self.s.doc.extrusion_settings(item.id).map(|s| (s.tool, s.height)),
                };
                if let Some((tool, height)) = tool {
                    let message = if self.s.doc.set_extrude(tool, height, both) {
                        if both { "Extrude on both sides" } else { "Extrude on one side" }
                    } else if both {
                        "Choose one side for Up to Face or Up to Next."
                    } else { "Extrude on one side" };
                    self.status(cx, message);
                    self.document_changed(cx);
                }
            }
        }
        if let Some(reverse) = self.ui.check_box(cx, ids!(reverse_direction)).changed(actions) {
            if self.s.props_item.is_some_and(|id| self.s.doc.set_extrusion_reversed(id, reverse)) {
                self.status(cx, if reverse { "Extrusion direction reversed" } else { "Extrusion direction restored" });
                self.document_changed(cx);
            }
        }
        if clicked(&self.ui,cx,ids!(from_edges)){self.toggle_edge_hole(cx);}
        if clicked(&self.ui, cx, ids!(centre_hole)) {
            if let Some(id) = self.s.props_item {
                self.s.hole_draft = None;
                let message = self.s.shown_hole_face.as_ref().map_or_else(
                    || "Pick a flat face on the input and press Use Pick to place the hole".into(), |f| f.place(&mut self.s.doc, id, None));
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(rib_flip)).changed(actions)) {
            if let Some(solid_model::Kind::Rib {thickness,..}) = self.s.doc.item(id).map(|i| &i.kind) {
                self.s.doc.set_rib(id,*thickness,value);
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(value)) = (self.s.props_item, self.ui.check_box(cx, ids!(whole_body)).changed(actions)) {
            if self.s.doc.set_whole_body(id, value) {
                self.status(cx, if value { "Copying the whole body" } else { "Repeating the feature on its body" });
                self.document_changed(cx);
            }
        }
        if let (Some(id), Some(keep)) = (self.s.props_item, self.ui.check_box(cx, ids!(keep_original)).changed(actions)) {
            if let Some(message) = patterns::set_keep_original(&mut self.s.doc, id, keep) {
                self.status(cx, &message);
                self.document_changed(cx);
            }
        }
        // Colour swatches.
        if let Some(id) = self.s.props_item {
            let swatches = [ids!(color0), ids!(color1), ids!(color2), ids!(color3), ids!(color4), ids!(color5), ids!(color6), ids!(color7)];
            for (i, swatch) in swatches.into_iter().enumerate() {
                if clicked(&self.ui, cx, swatch) {
                    self.command(cx, Command::Colour(id, SWATCHES[i]));
                }
            }
        }

        // Answers of the file dialogs.
        for action in actions {
            let Some(answer) = action.downcast_ref::<FileDialogAction>() else {
                continue;
            };
            if !matches!((answer, &self.s.asked),
                (FileDialogAction::FileSelected { .. } | FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_) | Asked::Import(_))) |
                (FileDialogAction::SaveFileSelected { .. } | FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save | Asked::Export(..)))) {
                continue;
            }
            if self.s.begin_interaction(Interaction::Command) { self.sync_section(cx); }
            let asked = self.s.asked.take();
            let kind = if matches!(asked, Some(Asked::Import(_))) { Discard::Import } else { Discard::Open };
            match (answer, asked) {
                (FileDialogAction::FileSelected { paths, .. }, Some(Asked::Open(approved_revision) | Asked::Import(approved_revision))) => {
                    if let Some(path) = paths.first() {
                        let open = Command::Discard(kind);
                        if self.commit_reply_field(cx) == Some(false) {
                            self.waiting_for_field = Some((open, self.s.doc.revision(), self.s.selection.clone()));
                        } else {
                            // The chooser was opened for this revision. A newer edit needs
                            // its own confirmation, with the selected file kept for that click.
                            self.s.confirm_discard = (self.s.doc.revision() == approved_revision).then_some(kind);
                            self.s.asked = Some(Asked::OpenSelected(path.clone()));
                            self.execute_command(cx, open);
                        }
                    }
                }
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Import(_))) => self.status(cx, "STEP import cancelled"),
                (FileDialogAction::FileCancelled { .. }, Some(Asked::Open(_))) => self.status(cx, "Open cancelled"),
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Save)) => {
                    self.close_prompt = None;
                    self.status(cx, "Save cancelled");
                }
                (FileDialogAction::SaveFileCancelled { .. }, Some(Asked::Export(_, file))) => self.status(cx, &format!("{} export cancelled",file.format.label())),
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Export(revision, stl))) => {
                    if self.commit_reply_field(cx) == Some(false) { continue; }
                    if let Some(reason) = self.s.export_view_refusal() {
                        self.status(cx, reason);
                    } else if revision == self.s.doc.revision() {
                        self.export_to(cx, path.clone(), stl);
                    } else {
                        let document = self.s.path.clone();
                        let format = stl.format;
                        self.start_file(cx, path.clone(), FileOperation::Save, move |path| {
                            let checked = export::chosen_output(path.to_owned(), document.as_deref(), format)?;
                            Ok(FileResult::ExportDestination(checked, format))
                        });
                    }
                }
                (FileDialogAction::SaveFileSelected { path, .. }, Some(Asked::Save)) => {
                    if self.commit_reply_field(cx) != Some(false) {
                        let (destination, mode) = dialog_destination(path.clone(), "solid");
                        self.write_document(cx, destination, mode, SaveRequest::SaveAs);
                    } else {
                        self.waiting_for_field = Some((Command::SaveAs, self.s.doc.revision(), self.s.selection.clone()));
                    }
                    if self.s.file.is_none() { self.close_prompt = None; }
                }
                _ => {}
            }
        }
    }
}

impl AppMain for App {
    fn command_line() -> Option<i32> {
        export::command_line()
    }

    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        // Makepad's light desktop theme.
        crate::makepad_widgets::theme_mod(vm);
        script_eval!(vm, {
            mod.theme = mod.themes.light
        });
        crate::makepad_widgets::widgets_mod(vm);
        solid_viewport::script_mod(vm);
        object_list::script_mod(vm);
        tree_menu::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.working_timer(cx, event);
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::ReturnKey) { solid_engine::sketch_trace::mark("Return"); }
        let draw = matches!(event, Event::Draw(_)) && solid_engine::sketch_trace::enabled();
        let _frame = draw.then(|| solid_engine::sketch_trace::span("frame"));
        if self.dismiss_tree_menu(cx,event) || self.click_choice_field(cx,event) { return; }
        if let Event::MouseDown(m)=event {
            if self.inspector.is_some() && !self.ui.widget(cx,ids!(viewport)).area().rect(cx).contains(m.abs)
                && !self.ui.widget(cx,ids!(driving_row)).area().rect(cx).contains(m.abs) {
                self.commit_fields(cx,None);
                self.inspector=None;
                self.refresh_sketches(cx);
                self.refresh_panels(cx);
            }
        }
        if matches!(event, Event::KeyDown(k) if k.key_code == KeyCode::Escape) && self.inspector.take().is_some() {
            self.ui.widget(cx, ids!(viewport)).set_key_focus(cx);
            self.refresh_sketches(cx);
            self.refresh_panels(cx);
            return;
        }
        if self.s.confirm_discard.is_some() || self.s.section_face_pending() {
            if let Some(input) = self.input_interaction(cx, event) {
                if self.s.begin_interaction(input) {
                    self.sync_section(cx);
                    if input == Interaction::Escape && !cx.key_focus_takes_text() {
                        self.status(cx, "Section face pick cancelled");
                        return;
                    }
                }
            }
        }
        if let Event::KeyDown(key) = event {
            if self.close_prompt == Some(close_prompt::ClosePrompt::Asking) {
                if key.key_code == KeyCode::Escape {
                    self.cancel_close_prompt(cx);
                    self.status(cx, "Close cancelled");
                } else { self.ui.handle_event(cx, event, &mut Scope::empty()); }
                return;
            }
            if self.s.open_elsewhere.is_some() {
                if key.key_code == KeyCode::Escape { self.answer_open_elsewhere(cx, false); }
                else { self.ui.handle_event(cx, event, &mut Scope::empty()); }
                return;
            }
            if self.s.file.is_some() {
                if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                    self.command(cx, cmd);
                }
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.mirror_waiting() {
                self.cancel_mirror_pick(cx);
                self.status(cx, "Mirror cancelled");
                return;
            }
            if key.key_code==KeyCode::Escape && self.s.edge_hole.take().is_some(){
                self.edge_reply=None;self.s.picks.clear();self.status(cx,"Edge picks cancelled");self.document_changed(cx);return
            }
            if key.key_code == KeyCode::Escape && self.s.hole_draft.take().is_some() {
                self.refresh_panels(cx);
                self.status(cx, "Hole position edit cancelled");
                return;
            }
            if key.key_code == KeyCode::Escape && self.ui.solid_viewport(cx, ids!(viewport)).cancel_section_drag(cx) {
                self.restore_section_drag(cx);
                return;
            }
            if key.key_code == KeyCode::Escape &&
                (self.ui.solid_viewport(cx, ids!(viewport)).cancel_transform_drag() || self.s.drag.is_some()) {
                if self.s.drag.is_some() {
                    self.s.restore_drag_placements();
                    self.drag_end(cx);
                }
                self.status(cx, if self.s.tool == Tool::Rotate { "Rotate cancelled" } else { "Move cancelled" });
                return;
            }
            if key.key_code == KeyCode::Escape && self.s.editor.as_ref().is_some_and(|e| e.drag.is_some()) {
                self.ui.handle_event(cx, event, &mut Scope::empty());
                return;
            }
            let chord = key.key_code == KeyCode::KeyA && (key.modifiers.logo || key.modifiers.control || key.modifiers.alt);
            if !chord && !cx.key_focus_takes_text() && self.sketch_key(cx, key.key_code, key.modifiers.alt) {
                return;
            }
            if key.key_code == KeyCode::Escape && !cx.key_focus_takes_text() {
                if let Some(name) = self.s.pending_feature_name() {
                    let s = &mut self.s;
                    for worker in [
                        s.modifier_worker.as_ref().filter(|_| s.pending_modifier.is_some() || s.pending_pattern.is_some()),
                        s.section_worker.as_ref().filter(|_| s.pending_sections.is_some()),
                        s.extrusion_worker.as_ref().filter(|_| s.pending_extrusion.is_some()),
                        s.revolve_worker.as_ref().filter(|_| s.pending_revolve.is_some()),
                    ].into_iter().flatten() { worker.cancel(); }
                    s.pending_modifier = None;
                    s.pending_pattern = None;
                    s.pending_sections = None;
                    s.pending_extrusion = None;
                    s.pending_revolve = None;
                    self.command(cx, Command::Pick(None, false));
                    self.status(cx, &format!("{name} cancelled"));
                    return;
                }
            }
            if key.key_code == KeyCode::Escape && !cx.key_focus_takes_text() && self.s.measuring() {
                self.clear_measurement(cx);
                return;
            }
            if let Some(cmd) = shortcut(key.key_code, key.modifiers, cx.key_focus_takes_text()) {
                self.command(cx, cmd);
                return;
            }
        }
        match event {
            // Remote quit and AppKit both use App. Only the remote command is dispatched
            // as injected input. Makepad exits on an unhandled request; Shutdown drains Save.
            Event::QuitRequested(request) if request.reason == QuitReason::App && cx.injected_by().is_some() => {
                self.clean_close = true; return;
            },
            Event::QuitRequested(request) if !self.allow_close(cx, Discard::Quit) => {
                request.handle();
                cx.cancel_quit();
                return;
            }
            Event::MacosMenuCommand(item) if *item == live_id!(quit) => {
                if self.allow_close(cx, Discard::Quit) { cx.quit(); }
                return;
            }
            Event::WindowCloseRequested(request)
                if self.ui.window(cx, ids!(main_window)).window_id() == Some(request.window_id)
                    && !self.request_window_close(cx) => request.accept_close.set(false),
            _ => {}
        }
        if let Event::TextInput(text) = event {
            if self.start_line_entry(cx, &text.input) { return; }
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        if matches!(event, Event::Draw(_)) && self.dimension_value_focus {
            self.focus_dimension_value(cx);
        }
        if draw { self.trace_sketch_frame(cx); }
        if self.builds_waiting_for_release && (matches!(event, Event::MouseUp(_) | Event::TouchUpdate(_) |
            Event::FingerCancel(_) | Event::WindowLostFocus(_))
            || matches!(event, Event::Actions(_)) && !cx.fingers.any_areas_captured() && self.s.accepts_commands()) {
            SignalToUI::set_ui_signal();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn wait_for_file(cx: &mut Cx, app: &mut App) {
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while app.s.file.is_some() {
            assert!(std::time::Instant::now() < limit);
            app.finish_file(cx);
            std::thread::yield_now();
        }
    }

    pub(crate) fn widget_tree_without_a_window() -> (Cx, App) {
        let mut cx = Cx::new(Box::new(|_, _| {}));
        let app = cx.with_vm(|vm| {
            let value = App::script_mod(vm);
            App::script_from_value(vm, value)
        });
        (cx, app)
    }

    #[test]
    fn back_bottom_and_left_are_available_on_the_standard_view_toolbar() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        for (id, name) in [
            (ids!(view_back), "Back"),
            (ids!(view_bottom), "Bottom"),
            (ids!(view_left), "Left"),
        ] {
            let button = app.ui.button(&cx, id);
            assert_eq!(button.text(), name);
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
            });
            app.handle_actions(&mut cx, &actions);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("{name} view"));
        }
    }

    #[test]
    fn move_and_rotate_feedback_use_a_single_space_before_the_value() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.drag_move(&mut cx, [20., 0., 0.]);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Move 20, 0, 0 mm");
        app.drag_rotate(&mut cx, 1, 15.);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Rotate 15 degrees about Y");
    }

    #[test]
    fn drawing_and_editing_through_widget_actions_updates_the_tree_fields_and_sketch_mode() {
        use solid_viewport::Snap;
        let (mut cx, mut app) = widget_tree_without_a_window();
        let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
            let button = app.ui.button(cx, path);
            let actions = cx
                .capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
        };
        let click = |cx: &mut Cx, app: &mut App, point| {
            let view = app.ui.solid_viewport(cx, ids!(viewport));
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(
                    view.widget_uid(),
                    ViewportAction::SketchClick { point, reach: 0.5, snap: Snap::Free, additive: false },
                )
            });
            app.handle_actions(cx, &actions);
        };
        let field = |cx: &mut Cx, app: &mut App, path: &[LiveId], text: &str| {
            let input = app.ui.text_input(cx, path);
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(input.widget_uid(), TextInputAction::Returned(text.into(), Default::default()))
            });
            app.handle_actions(cx, &actions);
        };
        assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
        press(&mut cx, &mut app, ids!(sketch_front));
        assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert!(!app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(app.ui.widget(&cx, ids!(sketch_bar)).visible());
        let a = app.s.selection[0];
        assert!(!app.s.tree_rows()[0].visibility_box);
        press(&mut cx, &mut app, ids!(add_box));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        press(&mut cx, &mut app, ids!(sketch_rectangle));
        click(&mut cx, &mut app, [2., 2.]);
        field(&mut cx, &mut app, ids!(sketch_size), "8x6");
        let rect = || solid_engine::Outline::Rect { center: [6., 5.], size: [8., 6.] };
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
        assert_eq!(app.s.doc.sketch_outline(a, 1), Some(rect()));
        for path in [ids!(tool_move), ids!(tool_rotate), ids!(tool_measure)] {
            press(&mut cx, &mut app, path);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        }
        press(&mut cx, &mut app, ids!(tool_select));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Pick: click an outline to edit it");
        assert!(app.ui.button(&cx, ids!(sketch_pick)).open());
        click(&mut cx, &mut app, [2., 2.]);
        click(&mut cx, &mut app, [10., 8.]);
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines.len(), 1);
        press(&mut cx, &mut app, ids!(undo));
        assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
        press(&mut cx, &mut app, ids!(redo));
        press(&mut cx, &mut app, ids!(finish_sketch));
        assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), "Front (XY)");
        assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "1 closed outline, area 48 mm2");
        assert!(!app.ui.widget(&cx, ids!(colour_row)).visible());
        assert!(app.ui.widget(&cx, ids!(feature_bar)).visible());
        assert!(!app.ui.widget(&cx, ids!(sketch_bar)).visible());
        press(&mut cx, &mut app, ids!(extrude));
        let f = app.s.selection[0];
        assert!(app.ui.widget(&cx, ids!(colour_row)).visible());
        assert!(app.ui.widget(&cx, ids!(both_sides)).visible());
        app.s.accept_body(f, solid_engine::Engine::build(&mut MeshEngine::new(), &app.s.doc.solid_of(f).unwrap()));
        app.refresh_measure(&mut cx);
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("480 mm3"));
        field(&mut cx, &mut app, ids!(param0), "-12");
        assert!(app.ui.label(&cx, ids!(status)).text().contains("Use Reverse Direction"));
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "10");
        let reverse = app.ui.check_box(&cx, ids!(reverse_direction));
        let actions = cx.capture_actions(|cx| cx.widget_action(reverse.widget_uid(), CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        field(&mut cx, &mut app, ids!(param0), "12");
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "12");
        let both = app.ui.check_box(&cx, ids!(both_sides));
        let actions = cx.capture_actions(|cx| cx.widget_action(both.widget_uid(), CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.s.doc.item(f).unwrap().kind, solid_model::Kind::Extrude { sketch: a, height: -12., both: true, draft: 0. });
        app.pick(&mut cx, Some(a), false);
        press(&mut cx, &mut app, ids!(edit_sketch));
        click(&mut cx, &mut app, [2., 4.]);
        assert_eq!(app.ui.text_input(&cx, ids!(param3)).text(), "6");
        field(&mut cx, &mut app, ids!(param2), "10");
        assert_eq!(app.s.doc.volume_of(f), Some(720.));
        assert!(app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        app.command(&mut cx, Command::Pick(Some(f), false));
        assert!(!app.ui.solid_viewport(&cx, ids!(viewport)).in_sketch());
        assert_eq!(app.s.selection, [f]);
    }

    #[test]
    fn selecting_another_row_reports_the_removal_of_an_unfinished_empty_sketch() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let body = app.s.doc.add(ShapeKind::Box);
        app.command(&mut cx, Command::Sketch(SketchCommand::New(Plane::Yz)));
        let empty = app.s.selection[0];
        app.pick_row(&mut cx, body, false, false);
        assert_eq!(app.s.selection, [body]);
        assert!(app.s.doc.item(empty).is_none());
        assert!(app.ui.label(&cx, ids!(status)).text().contains("Removed empty Sketch 1"));
    }

    #[test]
    fn a_double_click_edits_an_owned_sketch_and_backspace_removes_only_its_picked_outline() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let a = app.s.doc.add_sketch(Plane::Xz);
        let outline = solid_engine::Outline::Circle { center: [6., 4.], radius: 3. };
        app.s.doc.sketch_add(a, outline.clone()).unwrap();
        let feature = app.s.doc.extrude(a, 10.).unwrap();
        app.pick_row(&mut cx, a, false, true);
        assert_eq!(app.s.editor.as_ref().unwrap().drawing.tool, SketchTool::Pick);
        app.drawing_effect(&mut cx, Effect::Pick([9., 4.], 0.5));
        assert!(app.sketch_key(&mut cx, KeyCode::Backspace, false));
        assert!(app.s.doc.profile_of(a).unwrap().outlines.is_empty());
        assert!(app.sketch_key(&mut cx, KeyCode::Escape, false));
        assert!(app.s.editor.is_some());
        app.sketch_command(&mut cx, SketchCommand::Finish);
        assert!(app.s.editor.is_none());
        assert!(app.ui.label(&cx, ids!(status)).text().contains("feature needs"));
        assert_eq!(app.s.doc.parent_of(a), Some(feature));
        app.undo(&mut cx);
        assert_eq!(app.s.doc.profile_of(a).unwrap().outlines, [outline]);
    }

    #[test]
    fn returning_from_revolve_applies_the_angle_field_and_discards_stale_replies() {
        use solid_engine::{Engine, Outline};
        let (mut cx, mut app) = widget_tree_without_a_window();
        let sketch = app.s.doc.add_sketch(Plane::Yz);
        app.s.doc.sketch_add(sketch, Outline::Rect { center: [5., 6.], size: [2., 4.] }).unwrap();
        app.pick(&mut cx, Some(sketch), false);
        let job = app.s.revolve_job().unwrap();
        let mesh = MeshEngine::new().build(&job.bodies[0].1);
        app.s.doc.rename(sketch, "Ring profile");
        assert!(app
            .s
            .finish_revolve(solid_engine::Built { bodies: vec![(sketch, mesh)], revision: job.revision })
            .is_none());
        app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while app.s.selection == [sketch] {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let feature = app.s.selection[0];
        assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Angle");
        assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "360");
        let bad = apply_field(&mut app.s.doc, feature, Field::Size(0), "361");
        assert!(bad.contains("360"));
        apply_field(&mut app.s.doc, feature, Field::Size(0), "90");
        assert_eq!(app.s.doc.item(feature).unwrap().kind, solid_model::Kind::Revolve { sketch, angle: 90., axis: None });
    }

    #[test]
    fn deep_history_opens_through_the_window_controller_and_worker() {
        const CHILD: &str = "SOLID_DEEP_WINDOW_CONTROLLER_TEST";
        let Ok(chain) = std::env::var(CHILD) else {
            for chain in ["shell", "mixed"] {
                let status = std::process::Command::new(std::env::current_exe().unwrap())
                    .args(["--exact", "tests::deep_history_opens_through_the_window_controller_and_worker"])
                    .env(CHILD, chain).status().unwrap();
                assert!(status.success(), "{chain} window controller child exited with {status}");
            }
            return;
        };
        let mut doc = Document::new();
        doc.add(ShapeKind::Box);
        let mut json = doc.to_json();
        let end = json.rfind(']').unwrap();
        json.truncate(end);
        for id in 2..=2001 {
            use std::fmt::Write;
            let (tag, fields) = match (chain.as_str(), id % 4) {
                ("mixed", 0) => ("pattern", r#""type":"linear","axis":"x","count":2,"spacing":4"#),
                ("mixed", 1) => ("pattern", r#""type":"circular","axis":"z","count":3,"angle":360,"center":[0,0,0]"#),
                ("mixed", 2) => ("mirror", r#""plane":"yz","offset":4,"keep":true"#),
                _ => ("shell", r#""thickness":1,"open":null"#),
            };
            write!(json, r#",{{"id":{id},"name":"{tag} {id}","{tag}":{{"source":{},{fields}}},"suppressed":true,"position":[0.001,0,0],"rotation":[0,0,0],"color":[1,2,3],"visible":true}}"#, id - 1).unwrap();
        }
        json.push_str("]}");
        let path = std::env::temp_dir().join(format!("solid-deep-controller-{}.solid", std::process::id()));
        std::fs::write(&path, json).unwrap();
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.s.worker = Some(display_worker());
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.tree_rows().len(), 2002);
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !app.s.bodies.contains_key(&2001) {
            assert!(std::time::Instant::now() < limit, "worker did not return the root");
            app.take_built(&mut cx);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let mesh = &app.s.bodies[&2001].mesh;
        let center_x = (mesh.min[0] + mesh.max[0]) * 0.5;
        assert!((center_x - 1.999).abs() < 0.001, "placed source center is {center_x}");
        app.save_to(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn the_window_checks_id_capacity_before_one_or_two_item_edits() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let a = app.s.doc.add(ShapeKind::Box);
        let b = app.s.doc.add_sketch(Plane::Xz);
        app.s.doc.try_sketch_add(b, solid_engine::Outline::Circle { center: [0.; 2], radius: 1. }).unwrap();
        let json = app.s.doc.to_json().replace(r#""next_id": 3"#, r#""next_id": 9223372036854775805"#);
        app.s.doc = Document::from_json(&json).unwrap();
        app.s.selection = vec![a, b];
        assert!(!app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Cut))));
        assert_eq!(app.s.doc.items().len(), 2);
        assert!(app.command(&mut cx, Command::Add(ShapeKind::Box)));
        assert!(!app.command(&mut cx, Command::Add(ShapeKind::Box)));
        use patterns::PatternTool::{Circular, Linear, Mirror};
        app.s.selection = vec![a];
        for tool in [Linear, Circular, Mirror] {
            assert!(!app.command(&mut cx, Command::Pattern(tool)));
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "There are not enough item ids for this edit");
            assert!(app.s.pending_pattern.is_none());
        }
        assert_eq!(Document::from_json(&app.s.doc.to_json()).unwrap().items().len(), 3);
    }

    #[test]
    fn save_refuses_a_document_that_appeared_after_startup() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("first-save-{}.solid", std::process::id()));
        app.start_file(&mut cx, path.clone(), FileOperation::Open, |_| Ok(FileResult::NewPath(None)));
        wait_for_file(&mut cx, &mut app);
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        let flange = include_bytes!("../../samples/flange.solid");
        std::fs::write(&path, flange).unwrap();
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        let preserved = std::fs::read(&path).unwrap() == flange;
        std::fs::remove_file(&path).unwrap();
        assert!(preserved, "first Save overwrote the flange");
        assert!(app.s.doc.is_modified());
        assert!(app.ui.label(&cx, ids!(status)).text().contains("appeared on disk"));
    }

    #[test]
    fn explicit_save_as_after_a_conflict_establishes_the_new_disk_version() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let folder = std::env::temp_dir().join(format!("solid-save-as-conflict-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let original = folder.join("original.solid");
        let chosen = folder.join("chosen.solid");
        app.s.path = Some(original.clone());
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        std::fs::write(&original, b"independent edit").unwrap();
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        assert!(app.s.doc.is_modified());
        std::fs::write(&chosen, b"explicitly replaced").unwrap();
        app.s.asked = Some(Asked::Save);
        app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
            id: id!(dialog), path: chosen.clone(),
        })]);
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.path.as_ref(), Some(&chosen));
        assert!(!app.s.doc.is_modified());
        assert_eq!(Document::open(&chosen).unwrap().items(), app.s.doc.items());
        app.command(&mut cx, Command::Add(ShapeKind::Sphere));
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        assert!(!app.s.doc.is_modified());
        assert_eq!(Document::open(&chosen).unwrap().items(), app.s.doc.items());
        assert_eq!(std::fs::read(original).unwrap(), b"independent edit");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn first_save_reports_a_collision_even_when_the_folder_refuses_staging() {
        use std::os::unix::fs::PermissionsExt;
        let (mut cx, mut app) = widget_tree_without_a_window();
        let folder = std::env::temp_dir().join(format!("solid-first-collision-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("part.solid");
        app.s.path = Some(path.clone());
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        std::fs::write(&path, b"someone else's bytes").unwrap();
        let mode = folder.metadata().unwrap().permissions();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
        app.command(&mut cx, Command::Save);
        wait_for_file(&mut cx, &mut app);
        std::fs::set_permissions(&folder, mode).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"someone else's bytes");
        std::fs::remove_dir_all(folder).unwrap();
        assert!(app.s.doc.is_modified());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(),
            "part.solid appeared on disk after this document was started");
    }

    #[test]
    fn save_refuses_changed_bytes_after_open_and_after_its_own_save() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("external-edit-{}.solid", std::process::id()));
        for saved in [false, true] {
            std::fs::write(&path, include_bytes!("../../samples/flange.solid")).unwrap();
            app.open_from(&mut cx, path.clone());
            wait_for_file(&mut cx, &mut app);
            if saved {
                app.command(&mut cx, Command::Add(ShapeKind::Box));
                app.command(&mut cx, Command::Save);
                wait_for_file(&mut cx, &mut app);
                assert!(!app.s.doc.is_modified());
            }
            app.command(&mut cx, Command::Add(ShapeKind::Sphere));
            let mut other = std::fs::read(&path).unwrap();
            other[1] = b' '; // Same size and same inode, still valid JSON.
            std::fs::write(&path, &other).unwrap();
            app.command(&mut cx, Command::Save);
            wait_for_file(&mut cx, &mut app);
            let preserved = std::fs::read(&path).unwrap() == other;
            std::fs::remove_file(&path).unwrap();
            assert!(preserved, "ordinary Save overwrote another writer");
            assert!(app.s.doc.is_modified());
            assert!(app.ui.label(&cx, ids!(status)).text().contains("changed on disk"));
        }
    }

    #[test]
    fn file_operations_keep_the_live_document_until_the_ui_accepts_the_result() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        let path = std::env::temp_dir().join(format!("solid-busy-{}.solid", std::process::id()));
        app.save_to(&mut cx, path.clone());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
        assert!(app.s.doc.is_modified());
        assert!(!app.command(&mut cx, Command::Delete));
        assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
        assert_eq!(app.s.doc.items().len(), 1);
        wait_for_file(&mut cx, &mut app);
        assert!(!app.s.doc.is_modified());
        app.command(&mut cx, Command::Add(ShapeKind::Sphere));
        app.open_from(&mut cx, path.clone());
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Opening ...");
        assert!(!app.command(&mut cx, Command::Undo));
        assert_eq!(app.s.doc.items().len(), 2);
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.s.doc.items().len(), 1);
        std::fs::remove_file(&path).unwrap();
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not open"));
        assert_eq!(app.s.doc.items().len(), 1);
        app.save_to(&mut cx, path.join("missing/part.solid"));
        wait_for_file(&mut cx, &mut app);
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not save"));
        assert_eq!(app.s.path, Some(path));
    }

    #[test]
    fn a_waiting_file_worker_leaves_view_commands_live_and_preserves_the_busy_status() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let ui_thread = std::thread::current().id();
        let (release, wait) = std::sync::mpsc::channel();
        app.start_file(&mut cx, PathBuf::from("pending.solid"), FileOperation::Save, move |_| {
            assert_ne!(std::thread::current().id(), ui_thread);
            wait.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
            Err("Could not save pending.solid".into())
        });
        app.handle_signal(&mut cx);
        let button = app.ui.button(&cx, ids!(display_wireframe));
        let actions = cx.capture_actions(|cx| cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default())));
        app.handle_actions(&mut cx, &actions);
        assert_eq!(app.s.display, solid_viewport::Display::Wireframe);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
        release.send(()).unwrap();
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Could not save pending.solid");
    }

    #[test]
    fn open_reports_adjustments_in_the_window_and_save_clears_the_modified_state() {
        use solid_engine::{Constraint, Outline};
        let (mut cx, mut app) = widget_tree_without_a_window();
        let mut doc = Document::new();
        let sketch = doc.add_sketch(Plane::Xy);
        doc.try_sketch_add(sketch, Outline::Circle { center: [0.; 2], radius: 5. }).unwrap();
        doc.sketch_constrain(sketch, Constraint::Radius(1, 5.)).unwrap();
        let path = std::env::temp_dir().join(format!("solid-adjust-window-{}.solid", std::process::id()));
        std::fs::write(&path, doc.to_json().replace(r#""value": 5.0"#, r#""value": 10.0"#)).unwrap();
        app.open_from(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        let message = app.ui.label(&cx, ids!(status)).text();
        assert!(message.starts_with(&format!("Opened {}. ", path.file_name().unwrap().to_string_lossy())), "{message}");
        assert!(message.contains("Sketch 1 was adjusted to meet its dimensions"));
        assert!(app.s.doc.is_modified());
        app.save_to(&mut cx, path.clone());
        wait_for_file(&mut cx, &mut app);
        assert!(!app.s.doc.is_modified());
        assert!(Document::open(&path).unwrap().open_notes().is_empty());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn export_panel_reply_uses_the_save_worker_and_keeps_the_document_modified() {
        use solid_engine::Engine;
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("solid-export-worker-{}.stl", std::process::id()));
        let document = path.with_extension("solid");
        app.s.path = Some(document.clone());
        let id = app.s.doc.add(ShapeKind::Box);
        let job = app.s.next_job().unwrap();
        app.s.accept_body(id, MeshEngine::new().build(&job.bodies[0].1));
        app.s.prepare_stl().unwrap();
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let stl = loop {
            if let Some(result) = app.s.prepared_stl() { break result.unwrap(); }
            assert!(std::time::Instant::now() < limit);
            std::thread::yield_now();
        };
        app.s.asked = Some(Asked::Export(app.s.doc.revision(), stl));
        app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected {
            id: id!(dialog), path: path.clone(),
        })]);
        assert!(app.s.file.is_some(), "the panel callback completed the write inline");
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
        assert!(!app.command(&mut cx, Command::Delete));
        assert!(!app.command(&mut cx, Command::Discard(Discard::Close)));
        assert!(app.command(&mut cx, Command::Fit));
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Saving ...");
        wait_for_file(&mut cx, &mut app);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), format!("Exported 1 body to {}", path.display()));
        assert!(app.s.doc.is_modified());
        assert_eq!(app.s.path, Some(document));
        assert_eq!(std::fs::read(&path).unwrap().len(), 84 + 12 * 50);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn export_dialog_answers_report_cancellation_success_and_write_errors() {
        use solid_engine::Engine;
        use std::time::{Duration, Instant};
        let (mut cx, mut app) = widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        let job = app.s.next_job().unwrap();
        app.s.accept_body(id, MeshEngine::new().build(&job.bodies[0].1));
        let folder = std::env::temp_dir().join(format!("solid-stl-dialog-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("export.stl");
        let missing = folder.join("missing").join("export.stl");
        let document = folder.join("source");
        app.save_to(&mut cx, document.clone());
        wait_for_file(&mut cx, &mut app);
        let original = std::fs::read(&document).unwrap();
        for (answer, expected) in [
            (FileDialogAction::SaveFileCancelled { id: id!(dialog) }, "STL export cancelled".into()),
            (FileDialogAction::SaveFileSelected { id: id!(dialog), path: document.clone() },
                "The STL output is the open document".into()),
            (FileDialogAction::SaveFileSelected { id: id!(dialog), path: path.with_extension("") },
                format!("Exported 1 body to {}", path.display())),
            (FileDialogAction::SaveFileSelected { id: id!(dialog), path: missing.clone() },
                format!("Could not write {}", missing.display())),
        ] {
            app.command(&mut cx, Command::ExportStl);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Preparing STL");
            let deadline = Instant::now() + Duration::from_secs(5);
            while app.s.asked.is_none() {
                assert!(Instant::now() < deadline, "the STL encoder did not finish");
                app.show_export_dialog_when_ready(&mut cx);
                std::thread::yield_now();
            }
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Choose where to export the STL");
            app.handle_actions(&mut cx, &[Box::new(answer)]);
            wait_for_file(&mut cx, &mut app);
            assert!(app.ui.label(&cx, ids!(status)).text().starts_with(&expected));
            if expected == "STL export cancelled" { assert!(!path.exists()); }
        }
        assert_eq!(std::fs::read(&path).unwrap().len(), 84 + 12 * 50);
        assert!(!missing.exists());
        assert_eq!(std::fs::read(document).unwrap(), original);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_plain_click_on_an_objects_row_drops_its_picked_parts_and_a_shift_click_keeps_them() {
        use solid_engine::Engine;
        use solid_viewport::Part;
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.set_tool(&mut cx, Tool::Select);
        let body = app.s.doc.add(ShapeKind::Box);
        let other = app.s.doc.add(ShapeKind::Box);
        app.document_changed(&mut cx);
        for id in [body, other] {
            app.s.accept_body(id, MeshEngine::new().build(&app.s.doc.solid_of(id).unwrap()));
        }
        app.document_changed(&mut cx);
        let face = PickedPart { body, part: Part::Face(0), point: [0.; 3], normal: [0., 1., 0.] };
        app.command(&mut cx, Command::Part(Some(face), false));
        assert_eq!(app.s.picks, [face]);
        app.command(&mut cx, Command::Pick(Some(other), true));
        assert_eq!((app.s.picks.as_slice(), app.s.selection.as_slice()), ([face].as_slice(), [body, other].as_slice()));
        app.command(&mut cx, Command::Pick(Some(body), false));
        assert!(app.s.picks.is_empty());
        assert_eq!(app.s.selection, [body]);
    }

    #[test]
    fn a_viewport_click_reports_the_body_and_part_and_the_buttons_use_that_pick() {
        use solid_engine::Engine;
        use solid_viewport::Part;
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.set_tool(&mut cx, Tool::Select);
        let body = app.s.doc.add(ShapeKind::Box);
        app.document_changed(&mut cx);
        app.s.accept_body(body, MeshEngine::new().build(&app.s.doc.solid_of(body).unwrap()));
        app.document_changed(&mut cx);
        let id = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
        let hit = |cx: &mut Cx, app: &mut App, index, additive| {
            let actions = cx.capture_actions(|cx| {
                cx.widget_action(id, ViewportAction::Pick { id: None, additive });
                cx.widget_action(
                    id,
                    ViewportAction::PickPart {
                        body,
                        part: Part::Edge(index),
                        point: [0.; 3],
                        normal: [0.; 3],
                        additive,
                    },
                );
            });
            app.handle_actions(cx, &actions);
        };
        hit(&mut cx, &mut app, 0, false);
        hit(&mut cx, &mut app, 1, true);
        assert_eq!(app.s.picks.len(), 2);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Selected edge of Box 1");
        assert!(app.ui.label(&cx, ids!(hint)).text().starts_with("Edge of Box 1"));
        assert!(app.ui.label(&cx, ids!(selection_note)).text().starts_with("Picked: 2 edges"));
        let press = |cx: &mut Cx, app: &mut App, path: &[LiveId]| {
            let id = app.ui.button(cx, path).widget_uid();
            let actions = cx.capture_actions(|cx| cx.widget_action(id, ButtonAction::Clicked(Default::default())));
            app.handle_actions(cx, &actions);
        };
        press(&mut cx, &mut app, ids!(fillet));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while app.s.pending_modifier.is_some() {
            assert!(std::time::Instant::now() < deadline);
            app.take_built(&mut cx);
            std::thread::yield_now();
        }
        let f = app.s.selection[0];
        assert_eq!(app.ui.label(&cx, ids!(param0_label)).text(), "Radius");
        assert!(app.ui.widget(&cx, ids!(suppressed)).visible());
        assert!(app.ui.label(&cx, ids!(measure)).text().contains("mm3"));
        let checkbox = app.ui.check_box(&cx, ids!(suppressed)).widget_uid();
        let actions = cx.capture_actions(|cx| cx.widget_action(checkbox, CheckBoxAction::Change(true)));
        app.handle_actions(&mut cx, &actions);
        assert!(app.s.doc.item(f).unwrap().suppressed);
        press(&mut cx, &mut app, ids!(remove_feature));
        assert_eq!(app.s.selection, [body]);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Fillet 1 removed. Box 1 is back");
        assert!(!app.ui.widget(&cx, ids!(remove_feature)).visible());
        press(&mut cx, &mut app, ids!(sketch_top));
        assert!(!app.ui.widget(&cx, ids!(operation_bar)).visible());
        let rev = app.s.doc.revision();
        for id in [ids!(fillet), ids!(chamfer), ids!(shell), ids!(hole), ids!(sketch_on_face)] {
            press(&mut cx, &mut app, id);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Finish the sketch first");
        }
        assert_eq!(app.s.doc.revision(), rev);
        press(&mut cx, &mut app, ids!(finish_sketch));
        assert!(app.ui.widget(&cx, ids!(operation_bar)).visible());
    }

    #[test]
    fn toolbar_buttons_dispatch_each_operation_and_report_why_a_command_cannot_run() {
        // Instantiate the widget tree and dispatch button actions without starting an OS event loop.
        let (mut cx, mut app) = widget_tree_without_a_window();
        let save_as = app.ui.button(&cx, ids!(save_as)).widget_uid();
        let tree = cx.widget_tree();
        let names = |row: WidgetRef| {
            let mut names = Vec::new();
            row.children(&mut |_, child| {
                if child.borrow::<Button>().is_some() { names.push(child.text()); }
            });
            names
        };
        assert_eq!(names(tree.widget(tree.parent_of(save_as).unwrap())), [
            "New", "Open", "Recent", "Import STEP", "Save", "Save As", "Export STL", "Export STEP", "Undo", "Redo",
            "Select", "Move", "Rotate", "Measure", "Duplicate", "Delete", "Fit", "Front", "Back", "Top", "Bottom", "Right", "Left", "Iso", "Perspective", "Section",
            "Shaded Edges", "Shaded", "Wireframe",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(feature_bar))), [
            "Box", "Cylinder", "Sphere", "Cone", "Torus", "Sketch Front", "Sketch Top", "Sketch Right",
            "Sketch on Face", "Edit Sketch", "Rib",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(operation_bar))), [
            "Extrude", "Extrude Cut", "Revolve", "Sweep", "Loft", "Fillet", "Chamfer", "Shell", "Hole",
            "Linear Pattern", "Circular Pattern", "Mirror", "Union", "Cut", "Intersect", "Plane",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(sketch_bar))), [
            "Line", "Rectangle", "Circle", "Arc", "Centreline", "Slot", "Path", "Pick", "Finish Sketch", "Trim", "Centre Rectangle",
        ]);
        assert_eq!(names(app.ui.widget(&cx, ids!(relation_bar))), [
            "Horizontal", "Vertical", "Coincident", "Parallel", "Perpendicular", "Tangent", "Equal", "Fix",
            "Dimension", "Sketch Fillet", "Midpoint", "Sketch Ring", "Sketch Row", "Offset", "Sketch Mirror",
        ]);
        for (path, label) in [
            (ids!(combine_union), "Union"), (ids!(combine_cut), "Cut"),
            (ids!(combine_intersect), "Intersect"), (ids!(export_stl), "Export STL"),
        ] {
            let button = app.ui.button(&cx, path);
            assert_eq!(button.text(), label);
            let press = |cx: &mut Cx| cx.capture_actions(|cx| {
                cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()));
            });
            if label == "Export STL" {
                app.s.doc.add(ShapeKind::Box);
            }
            let actions = press(&mut cx);
            app.handle_actions(&mut cx, &actions);
            let expected = if label == "Export STL" { "Box 1 is still building" } else {
                "Select two or more bodies: the first one selected is the base"
            };
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), expected);
            app.s.drag_begin();
            let actions = press(&mut cx);
            app.handle_actions(&mut cx, &actions);
            assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Release the handle to use this command");
            app.drag_end(&mut cx);
            if label != "Export STL" {
                let a = app.s.doc.add(ShapeKind::Box);
                let b = app.s.doc.add(ShapeKind::Cylinder);
                app.pick(&mut cx, Some(b), false);
                app.pick(&mut cx, Some(a), true);
                let actions = press(&mut cx);
                app.handle_actions(&mut cx, &actions);
                let id = app.s.selection[0];
                assert!(app.s.doc.item(id).unwrap().name.starts_with(label));
                assert_eq!(app.s.doc.inputs_of(id)[0].id, b);
                assert_eq!(app.ui.label(&cx, ids!(size_heading)).text(), format!("{label} of 2 bodies"));
                assert_eq!(app.ui.label(&cx, ids!(measure)).text(), "building");
                app.pick(&mut cx, Some(b), false);
                assert_eq!(app.ui.label(&cx, ids!(position_heading)).text(), format!("{} position in Part 2 (mm)", app.s.doc.item(b).unwrap().name));
                assert_eq!(app.ui.text_input(&cx, ids!(param0)).text(), "15");
            }
            app.new_document(&mut cx);
        }
    }

    #[test]
    fn the_chooser_and_launch_path_offer_the_same_open_conflict_choice() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let path = std::env::temp_dir().join(format!("solid-open-choice-{}.solid", std::process::id()));
        let mut on_disk = Document::new();
        on_disk.add(ShapeKind::Cylinder);
        on_disk.save(&path).unwrap();
        let disk::OpenClaim::Held(_other) = disk::claim(&path, None, false).unwrap() else { panic!() };
        for launch in [true, false] {
            app.s.doc.add(ShapeKind::Box);
            let revision = app.s.doc.revision();
            if launch {
                app.read_document(&mut cx, path.clone(), true, None);
            } else {
                app.s.asked = Some(Asked::Open(revision));
                app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected {
                    id: id!(dialog), paths: vec![path.clone()],
                })]);
            }
            wait_for_file(&mut cx, &mut app);
            assert!(app.ui.view(&cx, ids!(open_conflict)).visible());
            assert!(app.ui.label(&cx, ids!(open_conflict_text)).text().contains("is already open in another copy of Solid"));
            assert_eq!(app.s.doc.revision(), revision);
            let button = if launch { ids!(cancel_open) } else { ids!(open_anyway) };
            let uid = app.ui.button(&cx, button).widget_uid();
            let actions = cx.capture_actions(|cx| cx.widget_action(uid, ButtonAction::Clicked(Default::default())));
            app.handle_actions(&mut cx, &actions);
            assert!(!app.ui.view(&cx, ids!(open_conflict)).visible());
            if launch {
                assert!(app.s.file.is_none());
                assert_eq!(app.s.doc.revision(), revision);
            } else {
                wait_for_file(&mut cx, &mut app);
                assert_eq!(app.s.doc.items(), on_disk.items());
            }
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn numbers_show_without_trailing_zeros() {
        assert_eq!(show_number(40.0), "40");
        assert_eq!(show_number(12.5), "12.5");
        assert_eq!(show_number(0.125), "0.125");
        assert_eq!(show_number(-0.0001), "0");
        assert_eq!(show_number(1.0004), "1");
        assert_eq!(show_number(-3.25), "-3.25");
    }

    #[test]
    fn the_measure_line_is_exact() {
        use solid_engine::Engine;
        let mut s = State::default();
        let id=s.doc.add(ShapeKind::Cylinder);
        for (r,line) in [(22.5,"45 x 40 x 45 mm, volume 63617.251 mm3"),(15.,"30 x 40 x 30 mm, volume 28274.334 mm3")] {
            s.doc.set_shape(id, Shape::Cylinder{radius:r,height:40.});
            s.accept_body(id,MeshEngine::new().build(&s.doc.solid_of(id).unwrap()));
            assert_eq!(s.measure(s.doc.item(id).unwrap()), line);
        }
    }

    #[test]
    fn the_title_names_the_file_and_marks_unsaved_changes() {
        assert_eq!(title_of(&None, false), "Untitled - Solid");
        assert_eq!(title_of(&Some(PathBuf::from("/tmp/bracket.solid")), true), "bracket.solid * - Solid");
    }

    #[test]
    fn a_dirty_close_requires_two_requests() {
        let mut pending = None;
        assert!(!may_discard(&mut pending, Some(Discard::Close), true));
        assert!(may_discard(&mut pending, Some(Discard::Close), true));
        assert!(pending.is_none());
        assert!(may_discard(&mut pending, Some(Discard::Close), false));
    }

    #[test]
    fn only_a_dialog_name_without_an_extension_gets_a_suffix() {
        let path = PathBuf::from("bracket");
        assert_eq!(dialog_destination(path.clone(), "solid").0, PathBuf::from("bracket.solid"));
        let path = PathBuf::from("bracket.part");
        assert_eq!(dialog_destination(path.clone(), "solid").0, path);
    }

    #[test]
    fn only_the_immediately_repeated_discard_is_confirmed() {
        let mut pending = None;
        for cmd in [Discard::New, Discard::Open, Discard::Close] {
            assert!(!may_discard(&mut pending, Some(cmd), true));
        }
        assert!(may_discard(&mut pending, None, true)); // Another command, even if it fails.
        assert!(!may_discard(&mut pending, Some(Discard::Close), true));
        assert!(may_discard(&mut pending, Some(Discard::Close), true));
    }

    #[test]
    fn leaving_a_rounded_field_alone_preserves_the_typed_precision_and_history() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        commit_field(&mut doc, id, Field::Size(0), "15", "12.34567").unwrap();
        let stored = doc.item(id).unwrap().shape().unwrap().params()[0].1;
        let revision = doc.revision();
        assert_eq!(stored, 12.34567);
        let shown = show_number(stored);
        assert!(commit_field(&mut doc, id, Field::Size(0), &shown, &shown).is_none());
        let mut reopened = Document::from_json(&doc.to_json()).unwrap();
        assert!(commit_field(&mut reopened, id, Field::Size(0), &shown, &shown).is_none());
        assert!(!reopened.is_modified());
        assert!(!reopened.can_undo());
        assert_eq!(doc.revision(), revision);
        assert!(doc.undo());
        assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 15.0);
    }

    #[test]
    fn document_commands_wait_until_the_drag_group_is_released() {
        let mut s = State::default();
        s.doc.add(ShapeKind::Box);
        assert!(s.command_allowed(Command::Undo));
        s.drag_begin();
        for cmd in [
            Command::Undo, Command::Redo, Command::Delete, Command::Duplicate, Command::SelectAll,
            Command::Pick(None, false), Command::Tool(s.tool), Command::Discard(Discard::New),
            Command::Discard(Discard::Open), Command::Discard(Discard::Close), Command::Save, Command::SaveAs,
        ] {
            assert!(!s.command_allowed(cmd), "{cmd:?} during drag");
        }
        let other = if s.tool == Tool::Move { Tool::Rotate } else { Tool::Move };
        assert!(s.command_allowed(Command::Tool(other)), "switching tool ends the current press");
        assert!(s.confirm_discard.is_none());
        s.doc.end_group();
        s.drag = None;
        assert!(s.command_allowed(Command::Undo));
    }

    #[test]
    fn a_reused_body_id_cannot_accept_an_older_jobs_result() {
        let s = State { root_builds: combine::BuildList { revision: 7, ..Default::default() }, ..State::default() };
        let finished = |revision| solid_engine::Built { revision, bodies: vec![(1, Err(solid_engine::BuildError::new("bad body")))] };
        assert!(s.current_result(finished(6)).is_none());
        assert_eq!(s.current_result(finished(7)).unwrap().bodies[0].0, 1);
    }

    #[test]
    fn hiding_a_selected_body_excludes_it_from_the_selection_and_select_all() {
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Sphere);
        s.select_all();
        assert_eq!(s.selection, [a, b]);
        s.doc.set_visible(a, false);
        s.retain_visible_selection();
        assert_eq!(s.selection, [b]);
        s.select_all();
        assert_eq!(s.selection, [b]);
    }

    #[test]
    fn shortcuts_belong_to_the_document_only_outside_a_text_field() {
        let mods = KeyModifiers { logo: true, ..Default::default() };
        assert!(matches!(shortcut(KeyCode::KeyZ, mods, false), Some(Command::Undo)));
        assert!(shortcut(KeyCode::KeyZ, mods, true).is_none());
        assert!(shortcut(KeyCode::Escape, mods, true).is_none());
    }

    #[test]
    fn returning_a_turn_to_its_start_preserves_the_exact_placement_and_redo() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Box);
        s.doc.set_rotation(id, [0.0, 0.0, 360.0]);
        s.doc.rename(id, "Next");
        s.doc.undo();
        let item = s.doc.item(id).unwrap().clone();
        s.drag = Some(vec![DragStart { id, position: item.position, rotation: item.rotation }]);
        s.doc.begin_group();
        s.rotate_drag(0, 35.0);
        s.rotate_drag(0, 0.0);
        s.doc.end_group();
        assert_eq!(s.doc.item(id), Some(&item));
        assert!(s.doc.redo());
        assert_eq!(s.doc.item(id).unwrap().name, "Next");
    }

    #[test]
    fn a_non_unicode_launch_path_keeps_its_original_bytes() {
        #[cfg(unix)]
        {
            use std::{ffi::OsString, os::unix::ffi::OsStringExt};
            let path = OsString::from_vec(b"bracket-\xff".to_vec());
            assert_eq!(launch_path([OsString::from("--remote"), path.clone()].into_iter()), Some(PathBuf::from(path)));
        }
    }

    #[test]
    fn property_edits_report_the_name_or_value_and_its_units() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        for (field, text, message) in [
            (Field::Name, "Pin", "Renamed to Pin"),
            (Field::Size(0), "22,5", "Radius 22.5 mm"),
            (Field::Position(1), "-3", "Position Y -3 mm"),
            (Field::Rotation(2), "90", "Rotation Z 90 degrees"),
        ] {
            assert_eq!(apply_field(&mut doc, id, field, text), message);
        }
    }

    #[test]
    fn a_failed_save_disarms_new_and_preserves_the_active_document() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        let id = app.s.doc.add(ShapeKind::Box);
        let new = Command::Discard(Discard::New);
        assert!(!app.command(&mut cx, new));
        // An empty path has no file name, so this failure is independent of filesystem permissions.
        app.s.path = Some(PathBuf::new());
        assert!(app.command(&mut cx, Command::Save));
        wait_for_file(&mut cx, &mut app);
        assert!(app.s.doc.is_modified());
        assert!(app.s.doc.item(id).is_some());
        assert!(app.ui.label(&cx, ids!(status)).text().starts_with("Could not save"));
        assert!(!app.command(&mut cx, new));
    }

    #[test]
    fn a_cut_far_from_its_origin_turns_about_the_same_built_bounds_as_its_view_handles() {
        use solid_engine::Engine;
        let mut s = State::default();
        let a = s.doc.add(ShapeKind::Box);
        let b = s.doc.add(ShapeKind::Cylinder);
        s.doc.set_position(a, [100., 0., 0.]);
        s.doc.set_position(b, [100., 0., 0.]);
        let cut = s.doc.combine(CombineMode::Cut, &[a, b]).unwrap();
        s.doc.set_position(cut, [10., 0., 0.]);
        s.accept_body(cut, MeshEngine::new().build(&s.doc.solid_of(cut).unwrap()));
        s.selection = vec![cut];
        let scene = SceneBody {
            id: cut,
            mesh: s.bodies[&cut].view.clone(),
            matrix: solid_engine::placement_matrix([10., 0., 0.], [0.; 3]),
            color: [0; 3],
        };
        let view = solid_viewport::view::selection_pivot([&scene].into_iter());
        assert_eq!(view, Some([110., 0., 0.]));
        assert_eq!(s.selection_pivot(), view);
        s.drag_begin();
        for turn in [35., 90., 180.] {
            s.rotate_drag(1, turn);
        }
        let p = s.doc.item(cut).unwrap().position;
        assert!((p[0] - 210.).abs() < 1e-8 && p[1].abs() < 1e-8 && p[2].abs() < 1e-8);
    }

    #[test]
    fn undo_and_redo_restore_the_ordered_selection_on_each_side_of_an_edit() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        let a = app.s.selection[0];
        app.command(&mut cx, Command::Add(ShapeKind::Cylinder));
        let b = app.s.selection[0];
        app.command(&mut cx, Command::Pick(Some(a), true));
        app.command(&mut cx, Command::Delete);
        app.undo(&mut cx);
        assert_eq!(app.s.selection, [b, a]);
        app.redo(&mut cx);
        assert!(app.s.selection.is_empty());
        app.undo(&mut cx);
        app.command(&mut cx, Command::Combine(CombineMode::Union));
        let result = app.s.selection.clone();
        app.command(&mut cx, Command::Pick(None, false));
        app.undo(&mut cx);
        assert_eq!(app.s.selection, [b, a]);
        app.redo(&mut cx);
        assert_eq!(app.s.selection, result);
    }

    #[test]
    fn undoing_deletion_from_a_part_heading_restores_the_heading_even_when_it_shares_a_feature_id() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.command(&mut cx, Command::Add(ShapeKind::Box));
        let stock = app.s.selection[0];
        let top = app.s.doc.fillet(stock, 1., vec![]).unwrap();
        app.pick_tree_row(&mut cx, top, true, false, false);
        app.command(&mut cx, Command::Delete);
        assert!(app.s.doc.items().is_empty());
        app.undo(&mut cx);
        assert_eq!(app.s.selection, [top]);
        assert!(app.s.headings.contains(&top), "Undo must restore the part heading");
        app.command(&mut cx, Command::Delete);
        assert!(app.s.doc.items().is_empty(), "Delete again should act on the same part");
    }

    #[test]
    fn undoing_a_parameter_edit_keeps_the_parent_selected_for_inspection() {
        let (mut cx, mut app) = widget_tree_without_a_window();
        app.add(&mut cx, ShapeKind::Box);
        let base = app.s.selection[0];
        app.add(&mut cx, ShapeKind::Cylinder);
        let cutter = app.s.selection[0];
        app.command(&mut cx, Command::Pick(Some(base), false));
        app.command(&mut cx, Command::Pick(Some(cutter), true));
        app.command(&mut cx, Command::Combine(CombineMode::Cut));
        let cut = app.s.selection.clone();
        app.command(&mut cx, Command::Pick(Some(cutter), false));
        app.s.doc.set_position(cutter, [4.; 3]);
        app.document_changed(&mut cx);
        app.command(&mut cx, Command::Pick(Some(cut[0]), false));
        app.undo(&mut cx);
        assert_eq!(app.s.selection, cut);
        app.redo(&mut cx);
        assert_eq!(app.s.selection, cut);
    }

    #[test]
    fn every_body_kind_turns_about_its_built_middle_and_sketches_have_no_handle() {
        use solid_engine::{Engine, FacePick, Outline, Segment};
        use solid_model::{Axis, PatternKind, Plane3};
        let mut s = State::default();
        let doc = &mut s.doc;
        let mut roots = Vec::new();
        let box_at = |doc: &mut Document| {
            let b = doc.add(ShapeKind::Box);
            doc.set_position(b, [70., 0., 0.]);
            b
        };
        roots.push(box_at(doc));
        for kind in [ShapeKind::Cylinder, ShapeKind::Sphere, ShapeKind::Cone, ShapeKind::Torus] {
            roots.push(doc.add(kind));
        }
        let a = box_at(doc);
        let b = doc.add(ShapeKind::Sphere);
        roots.push(doc.combine(CombineMode::Union, &[a, b]).unwrap());
        let top = FacePick { point: [0., 10., 0.], normal: [0., 1., 0.] };
        let a = box_at(doc);
        roots.push(doc.fillet(a, 1., vec![]).unwrap());
        let a = box_at(doc);
        roots.push(doc.chamfer(a, 1., vec![]).unwrap());
        let a = box_at(doc);
        roots.push(doc.shell(a, 2., Some(top)).unwrap());
        let a = box_at(doc);
        roots.push(doc.hole(a, 4., None, top).unwrap());
        for pattern in [
            PatternKind::Linear { axis: Axis::X, spacing: 50., count: 3 },
            PatternKind::Circular { axis: Axis::Y, center: [5.; 3], angle: 120., count: 3 },
        ] {
            let a = box_at(doc);
            roots.push(doc.pattern(a, pattern).unwrap());
        }
        let a = box_at(doc);
        roots.push(doc.mirror(a, Plane3::Yz, 5., true).unwrap());
        let profile = |doc: &mut Document, plane, center| {
            let sk = doc.add_sketch(plane);
            doc.sketch_add(sk, Outline::Circle { center, radius: 2. }).unwrap();
            sk
        };
        let sk = profile(doc, Plane::Xy, [9., 3.]);
        roots.push(doc.extrude(sk, 6.).unwrap());
        let sk = profile(doc, Plane::Xy, [9., 3.]);
        roots.push(doc.revolve(sk, 180.).unwrap());
        let sk = profile(doc, Plane::Yz, [0.; 2]);
        let rail = doc.add_sketch(Plane::Xy);
        doc.sketch_add_path(rail, [0.; 2], &[Segment::Line { to: [12., 0.] }], &[]).unwrap();
        roots.push(doc.sweep(sk, rail).unwrap());
        let a = profile(doc, Plane::Xy, [9., 3.]);
        let b = profile(doc, Plane::Xy, [9., 3.]);
        doc.set_position(b, [0., 0., 12.]);
        roots.push(doc.loft(&[a, b]).unwrap());
        let sketch = doc.add_sketch(Plane::Xy);
        s.selection = vec![sketch];
        assert_eq!(s.selection_pivot(), None);
        let mut engine = MeshEngine::new();
        for id in roots {
            let mesh = engine.build(&s.doc.solid_of(id).unwrap()).unwrap();
            let middle = std::array::from_fn(|i| (f64::from(mesh.min[i]) + f64::from(mesh.max[i])) / 2.);
            s.accept_body(id, Ok(mesh));
            s.selection = vec![id];
            let matrix = features::world_matrix(&s.doc, id);
            let expected = solid_viewport::math::apply(&matrix, middle);
            assert_eq!(s.selection_pivot(), Some(expected));
            s.drag_begin();
            s.rotate_drag(1, 90.);
            let after = solid_viewport::math::apply(&features::world_matrix(&s.doc, id), middle);
            assert!((0..3).all(|i| (after[i] - expected[i]).abs() < 1e-8));
            s.doc.end_group();
            s.drag = None;
        }
    }

    #[test]
    fn only_drawn_selected_bodies_turn_about_the_drawn_pivot() {
        use solid_engine::Engine;
        let mut s = State::default();
        let visible = s.doc.add(ShapeKind::Box);
        let hidden = s.doc.add(ShapeKind::Box);
        let unbuilt = s.doc.add(ShapeKind::Sphere);
        let mut engine = MeshEngine::new();
        let mesh = engine.build(&s.doc.solid_of(visible).unwrap()).unwrap();
        for id in [visible, hidden] {
            s.bodies.insert(id, BuiltBody { current: true, view: Arc::new(view_mesh(&mesh)), mesh: mesh.clone() });
        }
        s.selection = vec![visible, hidden, unbuilt];
        s.doc.set_visible(hidden, false);
        let originals = s.doc.items().to_vec();
        s.drag_begin();
        s.rotate_drag(1, 180.0);
        s.doc.end_group();
        assert_eq!(s.doc.item(visible).unwrap().position, originals[0].position);
        assert_ne!(s.doc.item(visible).unwrap().rotation, originals[0].rotation);
        assert_eq!(s.doc.items()[1..], originals[1..]);
    }

    #[test]
    fn return_commits_and_escape_restores_the_field_before_focus_goes_to_the_view() {
        let mut doc = Document::new();
        let id = doc.add(ShapeKind::Cylinder);
        let submit = FieldExit::Return("22.54321".into());
        assert!(submit.focuses_view());
        submit.finish(&mut doc, id, Field::Size(0), "15");
        assert_eq!(doc.item(id).unwrap().shape().unwrap().params()[0].1, 22.54321);
        let revision = doc.revision();
        let shown = show_number(22.54321);
        assert!(FieldExit::Escape.focuses_view());
        assert_eq!(FieldExit::Escape.finish(&mut doc, id, Field::Size(0), &shown).as_deref(), Some("Edit cancelled"));
        let blur = FieldExit::Blur(shown.clone());
        assert!(!blur.focuses_view());
        assert!(blur.finish(&mut doc, id, Field::Size(0), &shown).is_none());
        assert_eq!(doc.revision(), revision);
    }

    #[test]
    fn selection_colour_and_visibility_report_the_object_affected() {
        let mut s = State::default();
        let id = s.doc.add(ShapeKind::Sphere);
        s.select_all();
        assert_eq!(s.selection_status(), "Selected Sphere 1");
        assert_eq!(s.set_colour(id, [0, 16, 255]), "Recoloured Sphere 1 to #0010FF");
        assert_eq!(s.doc.item(id).unwrap().color, [0, 16, 255]);
        assert_eq!(s.set_visible(id, false), "Hidden Part 1");
        assert_eq!(s.selection_status(), "Nothing selected");
        assert_eq!(s.set_visible(id, true), "Shown Part 1");
    }
}

#[cfg(test)]
#[test]
fn alt_return_closes_the_outline_at_the_free_coordinates() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let s = app.s.selection[0];
    let points = [[0.,0.], [10.,4.], [0.2,10.]];
    for p in points {
        app.s.editor.as_mut().unwrap().drawing.place(p, 0.1, sketch_tools::Placement { point: None, free: true });
    }
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::ReturnKey, modifiers: KeyModifiers { alt: true, ..Default::default() },
        is_repeat: false, time: 0.,
    }));
    let geometry = app.s.doc.sketch_geometry(s).unwrap();
    assert!(geometry.constraints.is_empty());
    assert_eq!(geometry.points.into_iter().map(|(_, p)| p).collect::<Vec<_>>(), points);
}

#[cfg(test)]
#[test]
fn mirror_reply_preserves_the_source_name_being_typed() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.selection = vec![id];
    app.document_changed(&mut cx);
    let name = app.ui.text_input(&mut cx, ids!(name));
    name.set_key_focus(&mut cx);
    name.set_text(&mut cx, "Base plate");
    app.command(&mut cx, Command::Pattern(patterns::PatternTool::Mirror));
    app.mirror_chosen(&mut cx, Some(solid_model::Plane3::Yz));
    assert!(app.s.props_item.is_none());
    name.set_text(&mut cx, "Typed after Mirror");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.s.pending_pattern.is_some() {
        assert!(std::time::Instant::now() < deadline);
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(app.s.doc.item(id).unwrap().name, "Base plate");
    assert_eq!(app.s.doc.parent_of(id), Some(app.s.selection[0]), "Mirror must still complete");
}

#[cfg(test)]
#[test]
fn revolve_command_tries_the_next_centreline_after_a_crossing_axis() {
    use solid_model::{LooseCurve, SketchPoint::At};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add_sketch(Plane::Xy);
    app.s.doc.try_sketch_add(id, solid_engine::Outline::Circle { center: [10., 0.], radius: 2. }).unwrap();
    let mut valid = 0;
    for x in [10., 0.] {
        valid = app.s.doc.sketch_add_curve(id, LooseCurve::Line { a: At([x,0.]), b: At([x,10.]) }).unwrap();
    }
    app.s.selection = vec![id];
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.ui.label(&cx, ids!(status)).text().contains("Building") {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let name = app.s.doc.sketch_curve_name(id, valid).unwrap();
    assert!(matches!(app.s.doc.item(app.s.selection[0]).unwrap().kind,
        solid_model::Kind::Revolve { axis: Some(axis), .. } if axis == valid));
    assert!(app.ui.label(&cx, ids!(status)).text().contains(&name));
}
#[cfg(test)]
#[test]
fn cut_command_removes_material_from_a_translated_slanted_ledge() {
    use solid_engine::{placement_matrix, Engine, Outline, Plane3};
    use solid_viewport::math::{dot, sub};
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let a = &mut app.s;
    let floor = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        floor,
        Shape::Box {
            width: 40.,
            height: 4.,
            depth: 20.,
        },
    );
    a.doc.set_position(floor, [0., 2., 0.]);
    let post = a.doc.add(ShapeKind::Box);
    a.doc.set_shape(
        post,
        Shape::Box {
            width: 8.,
            height: 20.,
            depth: 10.,
        },
    );
    a.doc.set_position(post, [14., 12., 0.]);
    let stepped = a.doc.combine(CombineMode::Union, &[floor, post]).unwrap();
    a.doc.set_rotation(stepped, [0., 0., 23.]);
    a.doc.set_position(stepped, [55., 0., 0.]);
    let base = a.doc.mirror(stepped, Plane3::Yz, 0., false).unwrap();
    a.doc.set_suppressed(base, true);
    let mut e = MeshEngine::new();
    let m = e.build(&a.doc.solid_of(base).unwrap()).unwrap();
    a.accept_body(base, Ok(m.clone()));
    let (s, c) = 23_f64.to_radians().sin_cos();
    let n = [-s, c, 0.];
    let (t, &f) = m
        .face_of
        .iter()
        .enumerate()
        .find(|(_, f)| {
            let face = &m.face_info[**f as usize];
            face.normal.is_some_and(|k| dot(k, n) > 0.99999)
                && (dot(face.middle, n) + 55. * s - 4.).abs() < 0.001
        })
        .unwrap();
    let p = std::array::from_fn(|k| {
        m.indices[3 * t..3 * t + 3]
            .iter()
            .map(|&i| f64::from(m.positions[i as usize][k]) / 3.)
            .sum()
    });
    a.selection = vec![base];
    a.picks = vec![PickedPart {
        body: base,
        part: solid_viewport::Part::Face(f),
        point: p,
        normal: n,
    }];
    a.sketch_on_face().unwrap();
    let id = a.selection[0];
    let it = a.doc.item(id).unwrap();
    let plane = features::sketch_plane(
        placement_matrix(it.position, it.rotation),
        features::sketch(&a.doc, id).unwrap().plane,
    );
    let d = sub(
        [55. - 10. * c - 4. * s, -10. * s + 4. * c, 0.],
        plane.origin,
    );
    a.doc
        .try_sketch_add(
            id,
            Outline::Circle {
                center: [dot(d, plane.u), dot(d, plane.v)],
                radius: 1.,
            },
        )
        .unwrap();
    a.finish_sketch();
    a.selection = vec![base, id];
    app.document_changed(&mut cx);
    app.command(
        &mut cx,
        Command::Sketch(SketchCommand::Feature(Feature::Cut)),
    );
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.s.selection.len() == 2 {
        assert!(std::time::Instant::now() < until);
        app.take_built(&mut cx);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let a = &app.s;
    let cut = a.selection[0];
    let after = e.build(&a.doc.solid_of(cut).unwrap()).unwrap();
    assert!(
        (m.volume - after.volume - 4. * std::f64::consts::PI).abs() < 0.05,
        "removed {}",
        m.volume - after.volume
    );
}

#[cfg(test)]
#[test]
fn alt_return_in_the_size_field_completes_a_free_rectangle() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.new_sketch(Plane::Xy);
    let id = app.s.selection[0];
    let drawing = &mut app.s.editor.as_mut().unwrap().drawing;
    drawing.choose(SketchTool::Rectangle);
    drawing.place([0., 0.], 0.1, Default::default());
    let input = app.ui.text_input(&mut cx, ids!(sketch_size));
    let actions = cx.capture_actions(|cx| cx.widget_action(input.widget_uid(),
        TextInputAction::Returned("10x5".into(), KeyModifiers { alt: true, ..Default::default() })));
    app.size_action(&mut cx, &actions);
    let geometry = app.s.doc.sketch_geometry(id).unwrap();
    assert_eq!(geometry.curves.len(), 4);
    assert_eq!(geometry.constraints, [(1, solid_engine::Constraint::Fix(1))]);
}

#[cfg(test)]
#[test]
fn file_dialog_replies_respect_the_rendered_name_field() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.selection = vec![id];
    app.document_changed(&mut cx);
    let path = std::env::temp_dir().join(format!("solid-reply-field-{}.solid", std::process::id()));
    let name = app.ui.text_input(&mut cx, ids!(name));
    name.set_key_focus(&mut cx);
    name.set_text(&mut cx, "Before save");
    app.s.asked = Some(Asked::Save);
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::SaveFileSelected { id: id!(dialog), path: path.clone() })]);
    tests::wait_for_file(&mut cx, &mut app);
    let saved = Document::open(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(saved.item(id).unwrap().name, "Before save");
    name.set_text(&mut cx, "After save");
    app.s.asked = Some(Asked::Open(app.s.doc.revision()));
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected { id: id!(dialog), paths: vec![path] })]);
    assert_eq!(app.s.doc.item(id).unwrap().name, "After save");
    assert_eq!(app.s.confirm_discard, Some(Discard::Open));
}

#[cfg(test)]
#[test]
fn a_new_session_is_ready_to_pick_a_face() {
    let s = State::default();
    assert_eq!(s.tool, Tool::Select);
    assert!(s.part_picking());
}

#[cfg(test)]
#[test]
fn the_section_strip_follows_both_sets_of_toolbar_rows() {
    let (cx, app) = tests::widget_tree_without_a_window();
    let mut rows = Vec::new();
    let body = app.ui.widget(&cx, ids!(body));
    body.children(&mut |id, _| {
        if [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)].contains(&id) {
            rows.push(id);
        }
    });
    assert_eq!(rows, [id!(feature_bar), id!(operation_bar), id!(sketch_bar), id!(relation_bar), id!(section_bar)]);
}

#[cfg(test)]
#[test]
fn undo_and_redo_name_creation_edit_and_deletion() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.add(&mut cx, ShapeKind::Box);
    let id = app.s.selection[0];
    app.s.doc.set_position(id, [42., 10., 0.]);
    app.document_changed(&mut cx);
    app.command(&mut cx, Command::Delete);
    for (cmd, note) in [(Command::Undo, "Undo deletion of Box 1"), (Command::Undo, "Undo edit to Box 1"),
        (Command::Undo, "Undo creation of Box 1"), (Command::Redo, "Redo creation of Box 1"),
        (Command::Redo, "Redo edit to Box 1"), (Command::Redo, "Redo deletion of Box 1")] {
        app.command(&mut cx, cmd);
        assert_eq!(app.ui.label(&cx, ids!(status)).text(), note);
    }
}

#[cfg(test)]
#[test]
fn a_dirty_window_close_waits_for_one_of_three_answers_and_cancel_keeps_the_edit() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let window = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    let request_close = |app: &mut App, cx: &mut Cx| {
        let accepted = std::rc::Rc::new(std::cell::Cell::new(true));
        app.handle_event(cx, &Event::WindowCloseRequested(WindowCloseRequestedEvent {
            window_id: window, accept_close: accepted.clone(),
        }));
        accepted.get()
    };
    let choose = |app: &mut App, cx: &mut Cx, path: &[LiveId]| {
        let button = app.ui.button(cx, path);
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
    };
    assert!(request_close(&mut app, &mut cx));
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let before = app.s.doc.to_json();
    assert!(!request_close(&mut app, &mut cx));
    assert!(app.ui.view(&cx, ids!(close_prompt)).visible(), "the first close must present choices");
    for (path, text) in [(ids!(close_save), "Save"), (ids!(close_discard), "Do Not Save"), (ids!(close_cancel), "Cancel")] {
        assert_eq!(app.ui.button(&cx, path).text(), text);
    }
    assert!(!request_close(&mut app, &mut cx));
    choose(&mut app, &mut cx, ids!(close_cancel));
    assert!(!app.ui.view(&cx, ids!(close_prompt)).visible());
    assert!(app.s.is_modified());
    assert_eq!(app.s.doc.to_json(), before);
    assert!(!request_close(&mut app, &mut cx));
    choose(&mut app, &mut cx, ids!(close_discard));
    assert!(app.clean_close);
    // The platform may route the window's own close back as a request: it must pass.
    assert!(request_close(&mut app, &mut cx));
    assert!(!app.ui.view(&cx, ids!(close_prompt)).visible());
}

#[cfg(test)]
#[test]
fn close_save_waits_for_publication_and_a_conflict_keeps_the_document_open() {
    let path = std::env::temp_dir().join(format!("solid-close-save-{}.solid", std::process::id()));
    Document::new().save(&path).unwrap();
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.open_from(&mut cx, path.clone());
    tests::wait_for_file(&mut cx, &mut app);
    let save_and_close = |cx: &mut Cx, app: &mut App| {
        assert!(!app.request_window_close(cx));
        let button = app.ui.button(cx, ids!(close_save));
        let actions = cx.capture_actions(|cx| {
            cx.widget_action(button.widget_uid(), ButtonAction::Clicked(Default::default()))
        });
        app.handle_actions(cx, &actions);
        assert!(app.s.file.is_some());
        assert!(!app.clean_close);
    };

    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let external = format!("{}\n", std::fs::read_to_string(&path).unwrap());
    std::fs::write(&path, &external).unwrap();
    save_and_close(&mut cx, &mut app);
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.s.save_conflict.is_some());
    assert!(app.close_prompt.is_none());
    assert!(!app.clean_close);
    assert!(app.s.is_modified());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), external);

    app.close_save_choices(&mut cx);
    app.open_from(&mut cx, path.clone());
    tests::wait_for_file(&mut cx, &mut app);
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    save_and_close(&mut cx, &mut app);
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.clean_close);
    assert!(!app.s.is_modified());
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn native_quit_checks_unsaved_changes_and_waits_for_file_work() {
    fn quit_is_held(cx: &mut Cx, app: &mut App) -> bool {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::Menu));
        app.handle_event(cx, &event);
        let Event::QuitRequested(request) = event else { unreachable!() };
        let ops = cx.take_platform_ops();
        assert_eq!(ops.contains(&makepad_widgets::makepad_platform::CxOsOp::CancelQuit), request.handled.get());
        request.handled.get()
    }
    fn close_is_held(cx: &mut Cx, app: &mut App) -> bool {
        let accept_close = std::rc::Rc::new(std::cell::Cell::new(true));
        let window_id = app.ui.window(cx, ids!(main_window)).window_id().unwrap();
        app.handle_event(cx, &Event::WindowCloseRequested(WindowCloseRequestedEvent {
            window_id, accept_close: accept_close.clone(),
        }));
        !accept_close.get()
    }
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    assert!(!quit_is_held(&mut cx, &mut app));
    assert!(!close_is_held(&mut cx, &mut app));
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    assert!(quit_is_held(&mut cx, &mut app));
    assert!(app.ui.label(&cx, ids!(status)).text().contains("unsaved changes"));
    assert!(!quit_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert!(app.ui.view(&cx, ids!(close_prompt)).visible());
    app.cancel_close_prompt(&mut cx);

    let path = std::env::temp_dir().join(format!("solid-quit-{}.solid", std::process::id()));
    use makepad_widgets::makepad_platform::CxOsOp;
    // A quit during a Save is held, says so, and closes once the file is written (N-078).
    app.save_to(&mut cx, path.clone());
    assert!(quit_is_held(&mut cx, &mut app));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(),
        "Saving ... Solid will close when the file is written. Quit again to close without waiting");
    tests::wait_for_file(&mut cx, &mut app);
    assert!(cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid did not close once the file was written");
    assert!(!quit_is_held(&mut cx, &mut app));
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    // So does closing the window.
    app.command(&mut cx, Command::Add(ShapeKind::Cone));
    app.save_to(&mut cx, path.clone());
    assert!(close_is_held(&mut cx, &mut app));
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Close again to close without waiting"));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid did not close once the file was written");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    // A Save that fails keeps the window open to say why.
    app.command(&mut cx, Command::Add(ShapeKind::Sphere));
    app.save_to(&mut cx, path.with_file_name("solid-quit-missing-folder").join("part.solid"));
    assert!(quit_is_held(&mut cx, &mut app));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(!cx.take_platform_ops().contains(&CxOsOp::Quit), "Solid closed after a failed Save");
    assert!(app.ui.label(&cx, ids!(status)).text().ends_with("Solid did not close"));
    assert!(app.s.doc.is_modified());
    app.open_from(&mut cx, path.clone());
    assert!(quit_is_held(&mut cx, &mut app));
    assert!(close_is_held(&mut cx, &mut app));
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Opening ...");
    tests::wait_for_file(&mut cx, &mut app);
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn open_rechecks_a_feature_committed_while_the_chooser_was_up() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let sketch = app.s.doc.add_sketch(Plane::Yz);
    app.s.doc.sketch_add(sketch, solid_engine::Outline::Rect { center: [5., 6.], size: [2., 4.] }).unwrap();
    let original = std::env::temp_dir().join(format!("solid-open-feature-{}.solid", std::process::id()));
    let other = original.with_extension("other.solid");
    app.s.doc.save(&original).unwrap();
    Document::new().save(&other).unwrap();
    app.pick(&mut cx, Some(sketch), false);
    app.command(&mut cx, Command::Sketch(SketchCommand::Feature(Feature::Revolve)));
    let open = Command::Discard(Discard::Open);
    assert!(app.command(&mut cx, open));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while app.s.selection == [sketch] {
        assert!(std::time::Instant::now() < deadline);
        app.take_built(&mut cx);
        std::thread::yield_now();
    }
    assert!(app.s.doc.is_modified());
    app.handle_actions(&mut cx, &[Box::new(FileDialogAction::FileSelected {
        id: id!(dialog), paths: vec![other.clone()],
    })]);
    assert!(app.s.file.is_none(), "the choice discarded the newly built Revolve");
    assert_eq!(app.s.doc.items().len(), 2);
    assert!(app.s.doc.can_undo());
    assert!(app.ui.label(&cx, ids!(status)).text().contains("Click Open again to discard"));
    assert!(app.command(&mut cx, open));
    tests::wait_for_file(&mut cx, &mut app);
    assert!(app.s.doc.items().is_empty());
    assert_eq!(app.s.path.as_ref(), Some(&other));
    std::fs::remove_file(original).unwrap();
    std::fs::remove_file(other).unwrap();
}

#[cfg(test)]
#[test]
fn final_shutdown_waits_for_an_unacknowledged_save() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    let path = std::env::temp_dir().join(format!("solid-final-save-{}.solid", std::process::id()));
    // A slow writer: it is alive and has work for longer than any deadline (4 s).
    let revision = app.s.doc.revision();
    let save = app.s.doc.prepare_save(&path).unwrap();
    app.start_file(&mut cx, path.clone(), FileOperation::Save, move |_| {
        std::thread::sleep(std::time::Duration::from_secs(4));
        let version = save.write_recorded(WriteMode::CreateNew, |stage, dest, _| {
            std::fs::rename(stage, dest).map_err(|e| e.to_string())
        })?;
        Ok(FileResult::Saved(revision, None, version, None))
    });
    app.handle_event(&mut cx, &Event::Shutdown);
    assert!(app.s.file.is_none(), "shutdown left the file worker detached");
    assert!(path.exists(), "shutdown returned before the file was written");
    assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
    assert!(!app.s.doc.is_modified());
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn remote_quit_bypasses_discard_and_shutdown_finishes_the_save() {
    let slot = std::rc::Rc::new(std::cell::RefCell::new(None::<App>));
    let handler = slot.clone();
    let mut cx = Cx::new(Box::new(move |cx, event| {
        if let Some(app) = handler.borrow_mut().as_mut() { app.handle_event(cx, event); }
    }));
    let mut app = cx.with_vm(|vm| {
        let value = App::script_mod(vm);
        App::script_from_value(vm, value)
    });
    app.command(&mut cx, Command::Add(ShapeKind::Box));
    *slot.borrow_mut() = Some(app);
    let remote_quit = |cx: &mut Cx| {
        let event = Event::QuitRequested(QuitRequestedEvent::new(QuitReason::App));
        cx.dispatch_injected("", &event);
        let Event::QuitRequested(request) = event else { unreachable!() };
        assert!(!request.handled.get(), "the remote quit was held");
        assert!(!cx.take_platform_ops().contains(&makepad_widgets::makepad_platform::CxOsOp::CancelQuit));
    };
    remote_quit(&mut cx);
    assert!(cx.request_quit(QuitReason::App), "the native request must ask on the same dirty document");
    cx.take_platform_ops();

    let path = std::env::temp_dir().join(format!("solid-remote-save-{}.solid", std::process::id()));
    slot.borrow_mut().as_mut().unwrap().save_to(&mut cx, path.clone());
    remote_quit(&mut cx);
    {
        let mut state = slot.borrow_mut();
        let app = state.as_mut().unwrap();
        app.handle_event(&mut cx, &Event::Shutdown);
        assert_eq!(Document::open(&path).unwrap().items(), app.s.doc.items());
        app.open_from(&mut cx, path.clone());
    }
    remote_quit(&mut cx);
    tests::wait_for_file(&mut cx, slot.borrow_mut().as_mut().unwrap());
    std::fs::remove_file(path).unwrap();
}

#[cfg(test)]
#[test]
fn an_intervening_key_disarms_every_unsaved_document_warning_even_during_a_face_pick() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    app.s.toggle_section();
    for kind in [Discard::New, Discard::Open, Discard::Quit, Discard::Close] {
        for command in [Command::Tool(Tool::Measure), Command::Section, Command::Sketch(SketchCommand::Tool(SketchTool::Pick))] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.command(&mut cx, command);
            assert_eq!(app.s.confirm_discard, None);
        }
        assert!(!app.command(&mut cx, Command::Discard(kind)));
        let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
        app.handle_event(&mut cx, &Event::MouseDown(MouseDownEvent {
            abs: dvec2(1100., 200.), button: MouseButton::PRIMARY, window_id, modifiers: Default::default(),
            handled: Default::default(), time: 0.,
        }));
        assert_eq!(app.s.confirm_discard, None);
        for key_code in [KeyCode::Escape, KeyCode::KeyB] {
            assert!(!app.command(&mut cx, Command::Discard(kind)));
            app.s.section.picking_face = true;
            app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
                key_code, modifiers: Default::default(), is_repeat: false, time: 0.,
            }));
            assert_eq!(app.s.confirm_discard, None, "{kind:?} after {key_code:?}");
        }
    }
}

#[cfg(test)]
#[test]
fn the_quit_accelerator_leaves_its_own_warning_armed_for_the_native_quit_request() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::Quit)));
    app.handle_event(&mut cx, &Event::KeyDown(KeyEvent {
        key_code: KeyCode::KeyQ, modifiers: KeyModifiers { logo: true, ..Default::default() }, is_repeat: false, time: 0.,
    }));
    assert_eq!(app.s.confirm_discard, Some(Discard::Quit));
}

#[cfg(test)]
#[test]
fn wheel_navigation_interrupts_a_discard_warning_before_the_next_new() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    app.s.doc.add(ShapeKind::Box);
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
    let window_id = app.ui.window(&cx, ids!(main_window)).window_id().unwrap();
    app.handle_event(&mut cx, &Event::Scroll(makepad_widgets::makepad_platform::event::finger::ScrollEvent {
        window_id, scroll: dvec2(0., 120.), abs: dvec2(640., 400.), modifiers: Default::default(),
        handled_x: Default::default(), handled_y: Default::default(), is_mouse: true, time: 0., phase: Default::default(),
    }));
    assert!(!app.command(&mut cx, Command::Discard(Discard::New)));
}

#[cfg(test)]
#[test]
fn only_the_same_discard_can_confirm_and_only_the_face_picker_keeps_its_canvas_click() {
    use Interaction::*;
    let mut s = State::default();
    for kind in [Discard::New, Discard::Open, Discard::Quit, Discard::Close] {
        for input in [Canvas, FaceButton, Key, Escape, Command, Request(Discard::New),
            Request(Discard::Open), Request(Discard::Quit), Request(Discard::Close)] {
            s.confirm_discard = Some(kind);
            s.section.picking_face = true;
            s.begin_interaction(input);
            assert_eq!(s.confirm_discard.is_some(), input == Request(kind));
            assert_eq!(s.section.picking_face, matches!(input, Canvas | FaceButton | Key));
        }
    }
}

#[cfg(test)]
#[test]
fn an_unapplied_cut_reports_its_reason_while_a_pattern_is_pending() {
    let (mut cx, mut app) = tests::widget_tree_without_a_window();
    let id = app.s.doc.add(ShapeKind::Box);
    app.s.selection = vec![id];
    app.s.start_pattern(patterns::PatternTool::Linear);
    assert!(app.s.pending_pattern.is_some());
    let reply = solid_engine::Built { revision: app.s.doc.revision(), bodies: Vec::new() };
    app.apply_feature_reply(&mut cx, reply, State::finish_extrusion);
    assert_eq!(app.ui.label(&cx, ids!(status)).text(), "Command result could not be applied to the requested inputs");
}

#[cfg(test)]
#[test]
fn a_view_click_without_topology_requires_the_tree_for_a_feature_but_can_delete_a_plain_body() {
    let (mut cx,mut app) = tests::widget_tree_without_a_window();
    let stock = app.s.doc.add(ShapeKind::Box);
    let finish = app.s.doc.fillet(stock, 1., vec![]).unwrap();
    let simple = app.s.doc.add(ShapeKind::Cylinder);
    app.document_changed(&mut cx);
    let viewport = app.ui.solid_viewport(&cx, ids!(viewport)).widget_uid();
    for (body, expected) in [(finish, "select the feature in the tree"), (simple, "Deleted Cylinder 1")] {
        let actions = cx.capture_actions(|cx| cx.widget_action(viewport, ViewportAction::Pick {id: Some(body), additive: false}));
        app.handle_actions(&mut cx,&actions);
        app.command(&mut cx,Command::Delete);
        assert!(app.ui.label(&cx,ids!(status)).text().contains(expected));
    }
    app.pick_row(&mut cx,finish,false,false);
    app.command(&mut cx,Command::Delete);
    assert!(app.ui.label(&cx,ids!(status)).text().starts_with("Removed Fillet 1"));
}

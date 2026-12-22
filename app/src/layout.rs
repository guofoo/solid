//! The window's layout: the toolbar rows, the object list, the view, the properties panel and the status bar.

use super::*;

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
    // A toolbar is one row of 40 where the window holds its buttons. Where it does not, the
    // toolbar takes another row, in the same order, and the view below gives the height:
    // no button is ever off the window (toolwrap1). The rows are as tall as their tallest
    // button (34), centred, so one row stands where the fixed 40 had it.
    let Toolbar = Bar{
        height: Fit spacing: 2
        flow: Flow.Right{wrap: true row_align: RowAlign.Center}
        padding: Inset{left: 8 right: 8 top: 3 bottom: 3}
    }
    // A run of a toolbar's buttons that stays together on a row while it fits, and wraps
    // inside the toolbar's width when it does not. Two runs with the toolbar's
    // `distribute: SpaceBetween` stand at the two ends of one row, as a filler between them
    // put them, and the second takes a row of its own at the start when they do not fit.
    let ToolRun = View{
        width: Fit{max: FitBound.Rel{base: Base.Parent factor: 1.0}} height: Fit
        flow: Flow.Right{wrap: true row_align: RowAlign.Center}
    }
    // A prompt's row of choices (a tool in hand adds it): wraps like a toolbar.
    let ChoiceBar = Bar{flow: Flow.Right{wrap: true row_align: RowAlign.Center}}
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
    let PropertyNote = Label{width: Fill height: Fit text: "" draw_text.color: #x6b7280}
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
                    top_bar := Toolbar{
                        spacing: 0
                        distribute: Distribute.SpaceBetween
                        padding: Inset{left: 4 right: 4 top: 3 bottom: 3}
                        file_run := ToolRun{
                            new_doc := FileButton{text: "New" draw_icon.svg: crate_resource("self:resources/icons/file.new.svg")}
                            open_doc := FileButton{text: "Open" draw_icon.svg: crate_resource("self:resources/icons/file.open.svg")}
                            recent_doc := FileButton{text: "Recent" draw_icon.svg: crate_resource("self:resources/icons/file.recent.svg")}
                            import_step := FileButton{text: "Import STEP" draw_icon.svg: crate_resource("self:resources/icons/file.import_step.svg")}
                            save_doc := FileButton{grab_key_focus: false hide_keyboard_on_tap: false text: "Save" draw_icon.svg: crate_resource("self:resources/icons/file.save.svg")}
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
                        }
                        view_run := ToolRun{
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
                    }
                    recent_files := View{visible: false width: Fill height: Fit flow: Down}
                    recovery_offer := Bar{visible: false
                        recovery_text := Label{width: Fill draw_text.color: #x334763}
                        recover_open := Button{text: "Open Recovered"}
                        recover_discard := Button{text: "Discard"}
                    }
                    feature_bar := Toolbar{
                        shape_run := ToolRun{spacing: 2
                            add_box := ToolbarButton{text: "Box" draw_icon.svg: crate_resource("self:resources/icons/primitive.box.svg")}
                            add_cylinder := ToolbarButton{text: "Cylinder" draw_icon.svg: crate_resource("self:resources/icons/primitive.cylinder.svg")}
                            add_sphere := ToolbarButton{text: "Sphere" draw_icon.svg: crate_resource("self:resources/icons/primitive.sphere.svg")}
                            add_cone := ToolbarButton{text: "Cone" draw_icon.svg: crate_resource("self:resources/icons/primitive.cone.svg")}
                            add_torus := ToolbarButton{text: "Torus" draw_icon.svg: crate_resource("self:resources/icons/primitive.torus.svg")}
                        }
                        Sep{}
                        plane_sketch_run := ToolRun{spacing: 2
                            sketch_front := ToolbarButton{text: "Sketch Front" draw_icon.svg: crate_resource("self:resources/icons/sketch.front.svg")}
                            sketch_top := ToolbarButton{text: "Sketch Top" draw_icon.svg: crate_resource("self:resources/icons/sketch.top.svg")}
                            sketch_right := ToolbarButton{text: "Sketch Right" draw_icon.svg: crate_resource("self:resources/icons/sketch.right.svg")}
                            sketch_on_face := ModeButton{text: "Sketch on Face" draw_icon.svg: crate_resource("self:resources/icons/sketch.on_face.svg")}
                            edit_sketch := ToolbarButton{text: "Edit Sketch" draw_icon.svg: crate_resource("self:resources/icons/sketch.new.svg")}
                            rib := ToolbarButton{text: "Rib" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                        }
                    }
                    operation_bar := Toolbar{
                        profile_run := ToolRun{spacing: 2
                            extrude := ToolbarButton{text: "Extrude" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                            extrude_cut := ToolbarButton{text: "Extrude Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude_cut.svg")}
                            revolve := ToolbarButton{text: "Revolve" draw_icon.svg: crate_resource("self:resources/icons/feature.revolve.svg")}
                            revolve_cut := ToolbarButton{text: "Revolve Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.revolve.svg")}
                            sweep := ToolbarButton{text: "Sweep" draw_icon.svg: crate_resource("self:resources/icons/feature.sweep.svg")}
                            loft := ToolbarButton{text: "Loft" draw_icon.svg: crate_resource("self:resources/icons/feature.loft.svg")}
                        }
                        Sep{}
                        finishes_run := ToolRun{spacing: 2
                            fillet := ToolbarButton{text: "Fillet" draw_icon.svg: crate_resource("self:resources/icons/feature.fillet.svg")}
                            chamfer := ToolbarButton{text: "Chamfer" draw_icon.svg: crate_resource("self:resources/icons/feature.chamfer.svg")}
                            shell := ToolbarButton{text: "Shell" draw_icon.svg: crate_resource("self:resources/icons/feature.shell.svg")}
                            hole := ToolbarButton{text: "Hole" draw_icon.svg: crate_resource("self:resources/icons/feature.hole.svg")}
                            linear_pattern := ToolbarButton{text: "Linear Pattern" draw_icon.svg: crate_resource("self:resources/icons/feature.linear_pattern.svg")}
                            circular_pattern := ToolbarButton{text: "Circular Pattern" draw_icon.svg: crate_resource("self:resources/icons/feature.circular_pattern.svg")}
                            mirror := ToolbarButton{text: "Mirror" draw_icon.svg: crate_resource("self:resources/icons/feature.mirror.svg")}
                        }
                        Sep{}
                        combine_run := ToolRun{spacing: 2
                            combine_union := ToolbarButton{text: "Union" draw_icon.svg: crate_resource("self:resources/icons/feature.union.svg")}
                            combine_cut := ToolbarButton{text: "Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.cut.svg")}
                            combine_intersect := ToolbarButton{text: "Intersect" draw_icon.svg: crate_resource("self:resources/icons/feature.intersect.svg")}
                            add_plane := ToolbarButton{text: "Plane" draw_icon.svg: crate_resource("self:resources/icons/feature.plane.svg")}
                        }
                    }
                    sketch_bar := Toolbar{
                        visible: false
                        distribute: Distribute.SpaceBetween
                        draw_run := ToolRun{spacing: 2
                            sketch_line := ModeButton{text: "Line" draw_icon.svg: crate_resource("self:resources/icons/sketch.line.svg")}
                            sketch_rectangle := ModeButton{text: "Rectangle" draw_icon.svg: crate_resource("self:resources/icons/sketch.rectangle.svg")}
                            sketch_circle := ModeButton{text: "Circle" draw_icon.svg: crate_resource("self:resources/icons/sketch.circle.svg")}
                            sketch_arc := ModeButton{text: "Arc" draw_icon.svg: crate_resource("self:resources/icons/sketch.arc.svg")}
                            sketch_centreline := ModeButton{text: "Centreline" draw_icon.svg: crate_resource("self:resources/icons/sketch.construction.svg")}
                            sketch_slot := ModeButton{text: "Slot" draw_icon.svg: crate_resource("self:resources/icons/sketch.slot.svg")}
                            sketch_path := ModeButton{text: "Path" draw_icon.svg: crate_resource("self:resources/icons/sketch.chain.svg")}
                            sketch_pick := ModeButton{text: "Pick" draw_icon.svg: crate_resource("self:resources/icons/sketch.pick.svg")}
                            // The caption stays "Size" in every tool (N-370); what the field
                            // takes is in its hint (`sync_size_hint`). While a pattern's own
                            // fields take the numbers the field leaves the bar and its room
                            // holds its place (`sync_pattern_fields`).
                            sketch_size_label := Label{text: "Size"}
                            sketch_size := TextInput{width: 110 empty_text: "40 20 or 12.5"}
                            sketch_size_room := Label{visible: false width: 110 height: 22 margin: Inset{} padding: Inset{}
                                text: "in the panel" align: Align{x: 0.0 y: 0.5}
                                draw_text.color: #x6b7280}
                            finish_sketch := ToolbarButton{text: "Finish Sketch" draw_icon.svg: crate_resource("self:resources/icons/tool.accept.svg")}
                            sketch_marks := CheckBox{text: "Marks"}
                            sketch_trim := ModeButton{text: "Trim" draw_icon.svg: crate_resource("self:resources/icons/feature.cut.svg")}
                            sketch_centre_rect := ModeButton{text: "Centre Rectangle" draw_icon.svg: crate_resource("self:resources/icons/sketch.rectangle.svg")}
                            sketch_point := ModeButton{text: "Point" draw_icon.svg: crate_resource("self:resources/icons/sketch.constraint.coincident.svg")}
                            // The words about the part's edges change as the edges are checked,
                            // so their room is fixed (toolwrap1): as wide as "Pick a support edge
                            // or face" (166.25) and as high as a button. A longer sentence takes
                            // two lines in it (a little closer than a label's lines, so that two
                            // fit 34): the words alone never move a button or give the bar
                            // another row, and the view stays put while they change.
                            part_ready := Label{visible: false text: ""
                                width: 167 height: 34 align: Align{x: 0.0 y: 0.5}
                                draw_text.text_style.line_spacing: 1.1
                                padding: Inset{left: 3 right: 0 top: 0 bottom: 0}}
                        }
                        feature_run := ToolRun{spacing: 2
                            sketch_extrude := ToolbarButton{text: "Extrude" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                            sketch_extrude_cut := ToolbarButton{text: "Extrude Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude_cut.svg")}
                            sketch_revolve := ToolbarButton{text: "Revolve" draw_icon.svg: crate_resource("self:resources/icons/feature.revolve.svg")}
                            sketch_rib := ToolbarButton{text: "Rib" draw_icon.svg: crate_resource("self:resources/icons/feature.extrude.svg")}
                            sketch_sweep := ToolbarButton{text: "Sweep" draw_icon.svg: crate_resource("self:resources/icons/feature.sweep.svg")}
                            sketch_loft := ToolbarButton{text: "Loft" draw_icon.svg: crate_resource("self:resources/icons/feature.loft.svg")}
                            sketch_hole := ToolbarButton{text: "Hole" draw_icon.svg: crate_resource("self:resources/icons/feature.hole.svg")}
                        }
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
                        part_sketch_bar := ToolRun{
                            visible: false spacing: 3
                            convert := ToolbarButton{text: "Convert" draw_icon.svg: crate_resource("self:resources/icons/sketch.convert.svg")}
                            replace_edge := ToolbarButton{text: "Replace Reference" draw_icon.svg: crate_resource("self:resources/icons/sketch.reference.replace.svg")}
                            release_edge := ToolbarButton{text: "Release Reference" draw_icon.svg: crate_resource("self:resources/icons/sketch.reference.release.svg")}
                        }
                        // In the sketch, Revolve Cut ends the second row: the first is full at the
                        // demo's 1320 points, where a button more puts Loft and Hole off the window.
                        sketch_revolve_cut := ToolbarButton{text: "Revolve Cut" draw_icon.svg: crate_resource("self:resources/icons/feature.revolve.svg")}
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
                    mirror_choice := ChoiceBar{visible: false
                        Label{text: "Mirror plane"}
                        choose_mirror_plane := ButtonOutline{text: "Plane ▾" a11y_name: "Choose mirror plane"}
                        mirror_front := Button{text: "Front plane"}
                        mirror_top := Button{text: "Top plane"}
                        mirror_right := Button{text: "Right plane"}
                        cancel_mirror := Button{text: "Cancel Mirror"}
                    }
                    delete_prompt := Bar{visible: false
                        delete_question := Label{width: Fill height: Fit text: ""}
                        delete_confirm := Button{text: "Delete"}
                        delete_alone := Button{visible: false text: "Delete only"}
                        delete_cancel := Button{text: "Cancel"}
                    }
                    plane_choice := ChoiceBar{visible: false
                        Label{text: "Plane from"}
                        plane_front := Button{text: "Front plane" a11y_name: "Plane from Front"}
                        plane_top := Button{text: "Top plane" a11y_name: "Plane from Top"}
                        plane_right := Button{text: "Right plane" a11y_name: "Plane from Right"}
                        cancel_plane := Button{text: "Cancel Plane"}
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
                            circular_choice := View{visible: false width: Fill height: Fit flow: Down spacing: 4
                                circular_prompt := PropertyNote{}
                                Row{
                                    choose_circular_axis := ButtonOutline{text: "Axis ▾" a11y_name: "Choose pattern axis"}
                                    axis_x := Button{text: "X axis"}
                                    axis_y := Button{text: "Y axis"}
                                    axis_z := Button{text: "Z axis"}
                                }
                                cancel_circular := Button{text: "Cancel Circular Pattern"}
                            }
                            sketch_pick_task := View{
                                visible: false width: Fill height: Fit flow: Down spacing: 4
                                sketch_pick_help := PropertyNote{}
                                Row{sketch_pick_apply := Button{text: "Apply"} sketch_pick_cancel := Button{text: "Cancel"}}
                            }
                            sketch_pattern_fields := View{
                                visible: false width: Fill height: Fit flow: Down spacing: 4
                                copy_heading := Heading{text: "Sketch Row"}
                                copy_help := PropertyNote{}
                                Row{copy_count_label := Caption{text: "Count"} copy_count := Field{}}
                                copy_row_fields := View{width: Fill height: Fit flow: Down spacing: 4
                                    Row{copy_spacing_label := Caption{text: "Spacing"} copy_spacing := Field{}}
                                    Row{copy_direction_label := Caption{text: "Direction"} copy_direction := Field{empty_text: "X, Y or Line"} choose_copy_direction := ChoiceButton{visible: true a11y_name: "Choose direction"}}
                                    copy_grid := CheckBox{text: "Second direction"}
                                    copy_grid_fields := View{visible: false width: Fill height: Fit flow: Down spacing: 4
                                        Row{Caption{text: "Second Count"} copy_second_count := Field{}}
                                        Row{Caption{text: "Second Spacing"} copy_second_spacing := Field{}}
                                    }
                                }
                                Row{copy_apply := Button{text: "Apply Row"} copy_cancel := Button{text: "Cancel"}}
                            }
                            name_row := Row{Caption{text: "Name"} name := Field{}}
                            sketch_state := Label{visible: false width: Fill}
                            sketch_picks := Label{visible: false width: Fill}
                            legacy_row_note := PropertyNote{visible: false text: "This older row has no saved Count or Spacing. Its copies still follow the original."}
                            // As tall as its sentences: a row's notice wraps whole (smalls2 A,
                            // rule 1; a fixed 42 showed two lines and cut the rest).
                            note_row := View{
                                width: Fill height: Fit
                                // At least the two lines' height it had: a notice of one or two
                                // lines coming or going moves no field under it (review AS, 2).
                                note_floor := View{width: 0 height: 42}
                                View{
                                    width: Fill height: Fit flow: Down
                                    selection_note := Label{width: Fill text: "Nothing selected" draw_text.color: #x6b7280}
                                }
                            }
                            feature_pick_panel := View{
                                visible: false width: Fill height: Fit flow: Down spacing: 4
                                feature_pick_help := PropertyNote{}
                                Row{feature_pick_caption := Caption{text: ""} feature_pick_value := Field{}}
                                feature_pick_count_row := Row{Caption{text: "Count"} feature_pick_count := Field{}}
                                Row{feature_pick_apply := Button{text: "Apply"} feature_pick_cancel := Button{text: "Cancel"}}
                            }
                            props := View{
                                width: Fill height: Fit
                                flow: Down spacing: 4
                                driving_row := Row{visible: false driving_caption := Caption{text: "Value"} driving_value := Field{}}
                                size_heading := Heading{width: Fill text: "Size (mm)"}
                                param0_row := Row{param0_label := Caption{text: ""} param0 := Field{} choice0 := ChoiceButton{a11y_name: "Choose value"}}
                                param1_row := Row{param1_label := Caption{text: ""} param1 := Field{} choice1 := ChoiceButton{a11y_name: "Choose axis"}}
                                param2_row := Row{height: 28 param2_label := Caption{text: ""} param2 := Field{} choice2 := ChoiceButton{a11y_name: "Choose end"}}
                                param3_row := Row{height: 28 visible: false param3_label := Caption{text: ""} param3 := Field{} choice3 := ChoiceButton{a11y_name: "Choose second axis"}}
                                param4_row := Row{visible: false param4_label := Caption{text: ""} param4 := Field{} choice4 := ChoiceButton{a11y_name: "Choose hole kind"}}
                                param5_row := Row{visible: false param5_label := Caption{text: ""} param5 := Field{} choice5 := ChoiceButton{a11y_name: "Choose screw size"}}
                                param6_row := Row{visible: false param6_label := Caption{text: ""} param6 := Field{}}
                                param7_row := Row{visible: false param7_label := Caption{text: ""} param7 := Field{}}
                                constraint_rows := View{visible: false width: Fill height: Fit flow: Down}
                                separate_body := CheckBox{visible: false text: "Separate body"}
                                both_sides := CheckBox{visible: false text: "Both sides"}
                                reverse_direction := CheckBox{visible: false text: "Reverse Direction"}
                                cylinder_end_words := Caption{ visible: false width: Fill text: "" }
                                cylinder_zero_words := Caption{ visible: false width: Fill text: "" }
                                cylinder_other_end := ButtonOutline{ visible:false text: "Other end" }
                                centre_slot := View{visible: false width: Fill height: 28 flow: Right spacing: 3
                                    from_edges := ButtonOutline{text:"From two edges"}
                                    hole_points := ButtonOutline{text:"Sketch points"}
                                    centre_hole := ButtonOutline{
                                        visible: false text: "Centre"
                                        draw_bg +: {border_color: #x687b93 border_color_hover: #x425e80 border_color_down: #x334c68}
                                        draw_text +: {color: #x29415d color_hover: #x20344c color_down: #x17293c}
                                    }
                                }
                                rib_flip := CheckBox{visible: false text: "Flip rib side"}
                                pattern_second := CheckBox{visible: false text: "Second direction"}
                                whole_body := CheckBox{visible: false text: "Whole body"}
                                keep_original := CheckBox{visible: false text: "Keep Original"}
                                suppressed := CheckBox{visible: false text: "Suppressed"}
                                use_pick := Button{visible: false text: "Use Pick"}
                                remove_feature := Button{visible: false text: "Remove Feature"}
                                edges_row := Row{visible: false
                                    edges_count := Caption{text: ""}
                                    edit_edges := Button{text: "Edges"}
                                    finish_edges := Button{visible: false text: "Finish"}
                                    cancel_edges := Button{visible: false text: "Cancel Edges"}
                                }
                                // What was picked and, where the finish runs on round tangent edges,
                                // over how many (smalls2 B); wrapped, under the count.
                                edges_said := PropertyNote{visible: false}
                                take_away_lost := Button{visible: false text: "Take Away Lost"}
                                readouts := View{
                                    // Fixed at 184 while ordinary readouts fit: size_note_slot
                                    // (42, two lines), body_mass (20 + 6 margin, one line),
                                    // mass_note_slot (42, two lines) and build_state (74, three
                                    // lines, or 158 / eight lines when a failure hides the size
                                    // and mass slots), so settling between preview and the
                                    // settled answer moves nothing below (review E, S6). When a
                                    // readout needs more lines, ReadoutBox grows that slot by
                                    // whole rows and holds that height while the same item stays
                                    // selected (propswrap1, N-650, N-653).
                                    width: Fill height: Fit flow: Down
                                    readout_box := mod.widgets.ReadoutBox{
                                        width: Fill height: Fit flow: Down
                                        padding: Inset{right: 10}
                                        size_note_slot := View{width: Fill height: 42
                                            scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                            measure := PropertyNote{}
                                        }
                                        body_mass := Label{width: Fill height: 20 draw_text.color: #x6b7280}
                                        mass_note_slot := View{width: Fill height: 42
                                            scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                            mass_note := PropertyNote{visible: false padding: Inset{top: 3 bottom: 3}}
                                        }
                                        build_state_row := View{width: Fill height: 74 flow: Right spacing: 4
                                            build_state_slot := View{width: Fill height: Fill
                                                scroll_bars: ScrollBars{show_scroll_x: false show_scroll_y: true}
                                                build_state := PropertyNote{}
                                            }
                                            rebuild := Button{visible: false text: "Rebuild"}
                                        }
                                    }
                                }
                                placement_fields := View{width: Fill height: Fit flow: Down spacing: 4
                                    position_heading := Heading{width: Fill text: "Position (mm)"}
                                    Row{Caption{text: "X"} pos_x := Field{}}
                                    Row{Caption{text: "Y"} pos_y := Field{}}
                                    Row{Caption{text: "Z"} pos_z := Field{}}
                                    Heading{text: "Rotation (degrees)"}
                                    Row{Caption{text: "X"} rot_x := Field{}}
                                    Row{Caption{text: "Y"} rot_y := Field{}}
                                    Row{Caption{text: "Z"} rot_z := Field{}}
                                }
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
                    status_bar := Bar{
                        // Neither the bar nor the box clips: the further lines are drawn above them.
                        clip_y: false
                        // The bar keeps the height of one line whatever the status says, so the
                        // view above it keeps its rectangle, its camera and its picks (review of
                        // round 2, N-272: a hover tip of two lines made the view 17 points
                        // shorter, the view was fitted again, and v0.20's click took a face for
                        // the rim edge). A status of two or three lines grows upward out of this
                        // box over the bottom of the view, on the bar's own ground, drawn on an
                        // overlay of its own over the body (`StatusGround`): paint only, it
                        // handles no pointer event, and the view under it answers as if it were
                        // not there. One line sits where the tag has it: its node at 11,789 in a
                        // window 1320 x 820, with or without the hint (review AS, 2). The box's
                        // margin gives back the bar's spacing, so the status starts where it did.
                        status_box := View{
                            width: Fill height: 28 margin: Inset{right: -4}
                            align: Align{y: 1.0} clip_y: false
                            // One point up and one in from the right: the tag's one line.
                            status_ground := mod.widgets.StatusGround{
                                width: Fill height: Fit margin: Inset{right: 1 bottom: 1}
                                SolidView{
                                    width: Fill height: Fit
                                    draw_bg.color: #xeef0f4
                                    // The readout shares the last baseline or stands below the
                                    // status. Neither label takes width away from the other.
                                    flow: Overlay align: Align{x: 1.0 y: 1.0}
                                    status_line := View{
                                        width: Fill height: Fit
                                        // The ink of one line where the tag has it (rows 795 to 804 at
                                        // 1320 x 820, review AS's second read, 4): the label stands 1.5
                                        // lower in its ground, and the ground, set on the bar's bottom,
                                        // 1.5 lower again; its last line's ink keeps the 4 below it.
                                        status := Label{width: Fill margin: Inset{top: 1.5 bottom: -1.5} padding: Inset{left: 3 right: 3 top: 2 bottom: 4} text: "Ready" draw_text.color: #x4b5563}
                                    }
                                    sketch_status := Label{
                                        visible: false max_lines: 1 draw_text.color: #x4b5563
                                        // Match the status baseline and end at the right edge.
                                        margin: Inset{bottom: 2.5} padding: 0.
                                    }
                                }
                            }
                        }
                        open_conflict := Row{visible: false width: Fit
                            open_conflict_text := Label{text: "" draw_text.color: #x4b5563}
                            open_anyway := Button{text: "Open Anyway"}
                            cancel_open := Button{text: "Cancel"}
                        }
                        // The status has the first claim on the bar's line (N-283, 2): the hint
                        // takes what the status leaves of it, on one line cut with "…", or none
                        // (`App::refit_bar` sets its width).
                        hint := Label{padding: Inset{left: 3 right: 3 top: 3 bottom: 3} max_lines: 1 text_overflow: TextOverflow.Ellipsis text: "Drag: orbit   Shift-drag or right button: pan   Wheel: zoom   mm" draw_text.color: #x6b7280}
                    }
                    tree_menu := TreeMenu{}
                }
            }
        }
    }
}

/// The toolbars that take another row where the window does not hold their buttons, top to
/// bottom (toolwrap1). The prompts' rows (`mirror_choice`, `plane_choice`) wrap too; they come
/// and go with a command, not under a held pointer.
pub(crate) const WRAPPING_BARS: [&[LiveId]; 6] = [
    ids!(top_bar), ids!(feature_bar), ids!(operation_bar), ids!(sketch_bar), ids!(relation_bar), ids!(section_bar),
];

impl App {
    /// The view does not move under a held pointer (N-330). Within a mode and a width the rows
    /// do not change (N-370), but the mode can change while a button is down: a worker's answer
    /// can bring the reference buttons of a lost curve into a sketch's relation bar. So from the
    /// first press to the release of the last button down, every wrapping toolbar on the window
    /// keeps the height it was drawn with (a row it gains meanwhile is clipped under it), and
    /// then it takes the rows it needs. A release the window never sees does not hold the rows
    /// for good: the window losing the focus lets them go, and that button's next press and
    /// release do. A press counts its own button and leaves the others as they are: a button
    /// still down holds the rows whatever another one does (review BM, second read, finding 3).
    pub(crate) fn hold_toolbar_rows(&mut self, cx: &mut Cx, event: &Event) {
        let was_held = !self.buttons_down.is_empty();
        match event {
            Event::MouseDown(e) => self.buttons_down |= e.button,
            Event::MouseUp(e) => self.buttons_down.remove(e.button),
            Event::WindowLostFocus(_) => self.buttons_down = MouseButton::empty(),
            _ => return,
        }
        let held = !self.buttons_down.is_empty();
        if held == was_held { return; }
        for path in WRAPPING_BARS {
            let bar = self.ui.view(cx, path);
            let height = match held {
                true if bar.visible() => Size::Fixed(bar.area().rect(cx).size.y),
                true => continue,
                false => Size::fit(),
            };
            let Some(mut inner) = bar.borrow_mut() else { continue };
            if inner.walk.height == height { continue; }
            inner.walk.height = height;
            drop(inner);
            bar.redraw(cx);
        }
    }
}

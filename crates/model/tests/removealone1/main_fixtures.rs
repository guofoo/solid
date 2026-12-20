// Generated on unmodified main (6cf517db) after removing the repeat alone.
pub const MAIN_BOSS_LINEAR1D_CHAMFER: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 16,
  "units": "mm",
  "next_id": 8,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-50.0, -50.0]}, {"id": 2, "at": [50.0, -50.0]}, {"id": 3, "at": [50.0, 50.0]}, {"id": 4, "at": [-50.0, 50.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 10.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Sketch 2",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null]}],
      "sketch": {"plane": "xy", "support":{"body":2,"origin":[0.0, 0.0, 10.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 0.0, 1.0],"separate":false}, "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-25.0, -20.0]}, {"id": 2, "at": [-15.0, -20.0]}, {"id": 3, "at": [-15.0, -10.0]}, {"id": 4, "at": [-25.0, -10.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 10.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 4,
      "name": "Extrude 2",
      "extrude": {"sketch": 3, "height": 10.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 5,
      "name": "Union 1",
      "combine": {"mode": "union", "inputs": [2, 4]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 7,
      "name": "Chamfer 1",
      "pick_names": [{"faces":[{"item":4,"role":"side","curve":2,"parents":[{"item":6,"role":"instance 0","arity":0}]},{"item":4,"role":"top","parents":[{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0}]}],"description":"Extrude 2 edge (Line 2 / end)","curve_labels":["Line 2",null],"removed_owners":[[6,"Linear Pattern 1"]]}],
      "chamfer": {"source": 5, "size": 1.0, "edges": [[-15.0, -15.0, 20.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 7, false, None, 100995.0);
pub const MAIN_WHOLE_MIRROR_SKETCH_EXTRUDE: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 16,
  "units": "mm",
  "next_id": 7,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-28.0, -23.0]}, {"id": 2, "at": [-12.0, -23.0]}, {"id": 3, "at": [-12.0, -7.0]}, {"id": 4, "at": [-28.0, -7.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 4,
      "name": "Sketch 2",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0},{"item":3,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null],"removed_owners":[[3,"Mirror 1"]]}],
      "sketch": {"plane": "xy", "support":{"body":2,"origin":[0.0, 0.0, 20.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 0.0, 1.0],"separate":false}, "next_ids": [2, 2, 1], "points": [{"id": 1, "at": [-20.0, -15.0]}], "curves": [{"id": 1, "number": 1, "type": "circle", "center": 1, "radius": 2.0}], "constraints": [], "outlines": [{"id": 2, "curves": [1]}]},
      "position": [0.0, 0.0, 20.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 5,
      "name": "Extrude 2",
      "extrude": {"sketch": 4, "height": 3.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [168, 156, 200],
      "visible": true
    },
    {
      "id": 6,
      "name": "Union 1",
      "combine": {"mode": "union", "inputs": [2, 5]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 6, false, None, 5157.699111843078);
pub const MAIN_HOLE_CIRCULAR_HOLE: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 14,
  "units": "mm",
  "next_id": 6,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-50.0, -50.0]}, {"id": 2, "at": [50.0, -50.0]}, {"id": 3, "at": [50.0, 50.0]}, {"id": 4, "at": [-50.0, 50.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Hole 1",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null],"anchor":[-20.0, -15.0, 20.0]}],
      "hole": {"source": 2, "diameter": 10.0, "depth": 8.0, "at": {"point": [-20.0, -15.0, 20.0], "normal": [0.0, 0.0, 1.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 5,
      "name": "Hole 2",
      "pick_names": [{"faces":[{"item":3,"role":"floor","parents":[{"item":4,"role":"instance 0","arity":0}]}],"description":"the floor of Hole 1","curve_labels":[null],"anchor":[-20.0, -15.0, 12.0],"removed_owners":[[4,"Circular Pattern 1"]]}],
      "hole": {"source": 3, "diameter": 3.0, "depth": 4.0, "at": {"point": [-20.0, -15.0, 12.0], "normal": [0.0, 0.0, 1.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 5, false, None, 199343.40713539973);
pub const MAIN_WHOLE_LINEAR2D_SHELL: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 13,
  "units": "mm",
  "next_id": 5,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-28.0, -23.0]}, {"id": 2, "at": [-12.0, -23.0]}, {"id": 3, "at": [-12.0, -7.0]}, {"id": 4, "at": [-28.0, -7.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 4,
      "name": "Shell 1",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0},{"item":3,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null],"removed_owners":[[3,"Linear Pattern 1"]]}],
      "shell": {"source": 2, "thickness": 1.0, "open": {"point": [-20.0, -15.0, 20.0], "normal": [0.0, 0.0, 1.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 4, false, None, 1396.0);
pub const MAIN_POCKET_LINEAR1D_UPTOFACE: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 22,
  "units": "mm",
  "next_id": 10,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-50.0, -50.0]}, {"id": 2, "at": [50.0, -50.0]}, {"id": 3, "at": [50.0, 50.0]}, {"id": 4, "at": [-50.0, 50.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 20.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Sketch 2",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null]}],
      "sketch": {"plane": "xy", "support":{"body":2,"origin":[0.0, 0.0, 20.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 0.0, 1.0],"separate":false}, "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-25.0, -20.0]}, {"id": 2, "at": [-15.0, -20.0]}, {"id": 3, "at": [-15.0, -10.0]}, {"id": 4, "at": [-25.0, -10.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 20.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 4,
      "name": "Extrude 2",
      "extrude": {"sketch": 3, "height": -8.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 5,
      "name": "Cut 1",
      "combine": {"mode": "cut", "inputs": [2, 4]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 7,
      "name": "Sketch 3",
      "sketch": {"plane": "xy", "next_ids": [2, 2, 1], "points": [{"id": 1, "at": [-20.0, -15.0]}], "curves": [{"id": 1, "number": 1, "type": "circle", "center": 1, "radius": 2.0}], "constraints": [], "outlines": [{"id": 3, "curves": [1]}]},
      "position": [0.0, 0.0, -2.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [214, 194, 128],
      "visible": true
    },
    {
      "id": 8,
      "name": "Extrude 3",
      "extrude": {"sketch": 7, "height": 5.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [198, 140, 114],
      "visible": true
    },
    {
      "id": 9,
      "name": "Cut 2",
      "pick_names": [{"faces":[{"item":4,"role":"top","parents":[{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 2","curve_labels":[null],"removed_owners":[[6,"Linear Pattern 1"]]}],
      "combine": {"mode": "cut", "inputs": [5, 8], "end": "up_to_face"},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 9, false, None, 199049.2035526277);
pub const MAIN_CHAINED_BOSS_PLANE_CONSUMER: (&str, u64, bool, Option<u64>, f64) = (r####"{
  "format": "solid-document",
  "version": 19,
  "units": "mm",
  "next_id": 11,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xy", "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-50.0, -50.0]}, {"id": 2, "at": [50.0, -50.0]}, {"id": 3, "at": [50.0, 50.0]}, {"id": 4, "at": [-50.0, 50.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 10.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Sketch 2",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0}]}],"description":"the end of Extrude 1","curve_labels":[null]}],
      "sketch": {"plane": "xy", "support":{"body":2,"origin":[0.0, 0.0, 10.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 0.0, 1.0],"separate":false}, "next_ids": [5, 5, 5], "points": [{"id": 1, "at": [-25.0, -20.0]}, {"id": 2, "at": [-15.0, -20.0]}, {"id": 3, "at": [-15.0, -10.0]}, {"id": 4, "at": [-25.0, -10.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 1, "b": 2}, {"id": 2, "number": 2, "type": "line", "a": 2, "b": 3}, {"id": 3, "number": 3, "type": "line", "a": 3, "b": 4}, {"id": 4, "number": 4, "type": "line", "a": 4, "b": 1}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}], "outlines": [{"id": 2, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 10.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 4,
      "name": "Extrude 2",
      "extrude": {"sketch": 3, "height": 10.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 5,
      "name": "Union 1",
      "combine": {"mode": "union", "inputs": [2, 4]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 6,
      "name": "Linear Pattern 1",
      "pattern": {"source": 5, "whole_body": false, "type": "linear", "axis": "x", "spacing": 30.0, "count": 2},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 8,
      "name": "Plane 1",
      "pick_names": [{"faces":[{"item":4,"role":"top","parents":[{"item":4,"role":"outline 2","arity":0},{"item":6,"role":"instance 0","arity":0},{"item":7,"role":"instance 0","arity":0}]}],"description":"the end of Extrude 2","curve_labels":[null],"removed_owners":[[7,"Mirror 1"]]}],
      "plane": {"offset": 5.0, "faces": [{"body": 6, "base": "xy", "origin": [0.0, 0.0, 10.0], "u": [1.0, 0.0, 0.0], "normal": [0.0, 0.0, 1.0]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [118, 165, 193],
      "visible": true
    },
    {
      "id": 9,
      "name": "Sketch 3",
      "plane_link": {"plane": 8, "separate": false},
      "sketch": {"plane": "xy", "next_ids": [2, 2, 1], "points": [{"id": 1, "at": [0.0, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "circle", "center": 1, "radius": 2.0}], "constraints": [], "outlines": [{"id": 3, "curves": [1]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 10,
      "name": "Extrude 3",
      "extrude": {"sketch": 9, "height": 3.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"####, 10, false, Some(8), 37.69911184307752);

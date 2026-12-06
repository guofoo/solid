//! Three parts of the eleventh by-hand session (docs/notes/2026-12-06/by-hand-11/parts on main,
//! commit a413445c), copied as text: kept here, not as `.solid` files, so that no corpus takes them
//! up twice. Each opens on main (decision N-131).

/// `parts/twofail.solid`.
pub(super) const TWOFAIL: &str = r##"{
  "format": "solid-document",
  "version": 14,
  "units": "mm",
  "next_id": 6,
  "items": [
    {
      "id": 1,
      "name": "Box 1",
      "shape": {"type": "box", "width": 40.0, "height": 2.0, "depth": 30.0},
      "position": [0.0, -9.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Fillet 1",
      "pick_names": [{"faces":[{"item":1,"role":"front"},{"item":1,"role":"top"}],"description":"Box 1 edge (front / top)","curve_labels":[null,null]}],
      "fillet": {"source": 1, "radius": 3.0, "edges": [[0.0, 10.0, 15.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 3,
      "name": "Hole 1",
      "pick_names": [{"faces":[{"item":1,"role":"top"}],"description":"the top of Box 1","curve_labels":[null],"anchor":[15.0, 10.0, 0.0]}],
      "hole": {"source": 2, "diameter": 5.0, "depth": null, "at": {"point": [15.0, 10.0, 0.0], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 10.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 4,
      "name": "Box 2",
      "shape": {"type": "box", "width": 40.0, "height": 2.0, "depth": 30.0},
      "position": [0.0, -9.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 5,
      "name": "Fillet 2",
      "pick_names": [{"faces":[{"item":4,"role":"front"},{"item":4,"role":"top"}],"description":"Box 2 edge (front / top)","curve_labels":[null,null]}],
      "fillet": {"source": 4, "radius": 3.0, "edges": [[0.0, 10.0, 15.0]]},
      "suppressed": false,
      "position": [60.0, 10.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    }
  ]
}
"##;

/// `parts/hinge.solid`.
pub(super) const HINGE: &str = r##"{
  "format": "solid-document",
  "version": 26,
  "units": "mm",
  "next_id": 13,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xz", "datums": [6, null, null], "next_ids": [7, 6, 10], "points": [{"id": 1, "at": [0.0, 0.0]}, {"id": 2, "at": [-44.99999999999999, -20.0]}, {"id": 3, "at": [45.0, -20.0]}, {"id": 4, "at": [44.99999999999999, 20.0]}, {"id": 5, "at": [-44.99999999999999, 20.0]}, {"id": 6, "at": [0.0, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "line", "a": 2, "b": 3}, {"id": 2, "number": 2, "type": "line", "a": 3, "b": 4}, {"id": 3, "number": 3, "type": "line", "a": 4, "b": 5}, {"id": 4, "number": 4, "type": "line", "a": 5, "b": 2}, {"id": 5, "number": 5, "type": "line", "a": 2, "b": 4, "construction": true, "guide": true}], "constraints": [{"id": 1, "type": "horizontal", "curve": 1}, {"id": 2, "type": "vertical", "curve": 2}, {"id": 3, "type": "horizontal", "curve": 3}, {"id": 4, "type": "vertical", "curve": 4}, {"id": 5, "number": 1, "type": "length", "curve": 1, "value": 90.0}, {"id": 6, "number": 2, "type": "length", "curve": 2, "value": 40.0}, {"id": 7, "type": "midpoint", "point": 1, "curve": 5}, {"id": 8, "type": "fix", "point": 6}, {"id": 9, "type": "coincident", "a": 1, "b": 6}], "outlines": [{"id": 1, "curves": [1, 2, 3, 4], "rectangle": true}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 4.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Sketch 2",
      "pick_names": [{"faces":[{"item":2,"role":"side","curve":4}],"description":"the side of Extrude 1 along Line 4","curve_labels":["Line 4"]},{"faces":[{"item":2,"role":"side","curve":1},{"item":2,"role":"side","curve":4}],"description":"Extrude 1 edge (Line 1 / Line 4)","curve_labels":["Line 1","Line 4"]}],
      "sketch": {"plane": "yz", "part_curves":[[4,5]], "support":{"body":2,"origin":[-30.0, 0.0, 0.0],"u":[-1.4997597826618576e-32, -1.2246467991473532e-16, 1.0],"normal":[-1.0, 0.0, 0.0],"separate":false}, "next_ids": [9, 6, 7], "points": [{"id": 4, "at": [20.0, 3.0000000000000027]}, {"id": 5, "at": [20.0, 3.0000000000000027]}, {"id": 6, "at": [20.0, 2.4492935982947065e-15]}], "curves": [{"id": 3, "number": 1, "type": "circle", "center": 4, "radius": 4.0}, {"id": 4, "number": 1, "type": "line", "a": 5, "b": 6, "drawing": true}], "constraints": [{"id": 3, "number": 1, "type": "diameter", "curve": 3, "value": 8.0}, {"id": 4, "type": "point_on", "point": 4, "curve": 4}, {"id": 6, "number": 1, "type": "distance", "a": 6, "b": 4, "value": 3.0}], "outlines": [{"id": 3, "curves": [3]}]},
      "position": [-30.000000000000014, 0.0, 0.0],
      "rotation": [180.0, -0.0, 180.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 4,
      "name": "Extrude 2",
      "extrude": {"sketch": 3, "height": -12.0, "both": false, "draft": 0.0},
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
      "pattern": {"source": 5, "whole_body": false, "type": "linear", "axis": "x", "spacing": 24.0, "count": 4},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 7,
      "name": "Hole 1",
      "pick_names": [{"faces":[{"item":2,"role":"side","curve":4}],"description":"the side of Extrude 1 along Line 4","curve_labels":["Line 4"],"anchor":[-30.0, 2.9999999999999973, 20.0]}],
      "hole": {"source": 6, "diameter": 5.0, "depth": null, "at": {"point": [-30.0, 2.9999999999999973, 20.0], "normal": [-1.0, 0.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 8,
      "name": "Hole 2",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 1","arity":0}]}],"description":"the top of Extrude 1","curve_labels":[null],"anchor":[-20.0, 3.0, -8.0]}],
      "hole": {"source": 7, "diameter": 4.5, "depth": null, "at": {"point": [-20.0, 3.0, -8.0], "normal": [0.0, 1.0, 0.0]}, "size": "M4", "kind": "Countersink", "sink_diameter": 9.4, "angle": 90.0},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 9,
      "name": "Linear Pattern 2",
      "pattern": {"source": 8, "whole_body": false, "type": "linear", "axis": "x", "spacing": 40.0, "count": 2},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 10,
      "name": "Mirror 1",
      "mirror": {"source": 9, "whole_body": false, "plane": "xy", "offset": 0.0, "keep": true},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 11,
      "name": "Fillet 1",
      "pick_names": [{"faces":[{"item":2,"role":"side","curve":2},{"item":2,"role":"side","curve":3}],"description":"Extrude 1 edge (Line 2 / Line 3)","curve_labels":["Line 2","Line 3"]},{"faces":[{"item":2,"role":"side","curve":3},{"item":2,"role":"side","curve":4}],"description":"Extrude 1 edge (Line 3 / Line 4)","curve_labels":["Line 3","Line 4"]}],
      "fillet": {"source": 10, "radius": 5.0, "edges": [[30.0, 1.5, -20.0], [-30.0, 1.5, -20.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 12,
      "name": "Chamfer 1",
      "pick_names": [{"faces":[{"item":2,"role":"side","curve":2},{"item":7,"role":"wall"}],"description":"edge at Extrude 1 Line 2 / Hole 1 wall","curve_labels":["Line 2",null]},{"faces":[{"item":2,"role":"side","curve":4},{"item":7,"role":"wall"}],"description":"edge at Extrude 1 Line 4 / Hole 1 wall","curve_labels":["Line 4",null]}],
      "chamfer": {"source": 11, "size": 0.5, "edges": [[30.0, 0.9999999999999956, 19.999999999999996], [-30.0, 0.9999999999999996, 20.0]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"##;

/// `parts/link-redraw.solid`.
pub(super) const LINK_REDRAW: &str = r##"{
  "format": "solid-document",
  "version": 45,
  "units": "mm",
  "next_id": 17,
  "items": [
    {
      "id": 1,
      "name": "Sketch 1",
      "sketch": {"plane": "xz", "datums": [2, 3, null], "next_ids": [10, 8, 21], "points": [{"id": 1, "at": [9.029249334433116e-11, 2.4246443692958114e-19]}, {"id": 2, "at": [0.0, 0.0]}, {"id": 3, "at": [140.00000000010056, 1.439676739949336e-20]}, {"id": 4, "at": [-1.0, 0.0]}, {"id": 5, "at": [1.0, 0.0]}, {"id": 6, "at": [2.321428568566159, 24.891986048224467]}, {"id": 7, "at": [141.11428571440794, 11.948153302910411]}, {"id": 8, "at": [2.321428568566159, -24.891986048224467]}, {"id": 9, "at": [141.11428571440794, -11.948153302910411]}], "curves": [{"id": 1, "number": 1, "type": "arc", "center": 1, "start": 6, "end": 8, "clockwise": false}, {"id": 2, "number": 2, "type": "arc", "center": 3, "start": 9, "end": 7, "clockwise": false}, {"id": 3, "number": 1, "type": "line", "a": 4, "b": 5, "construction": true, "guide": true}, {"id": 5, "number": 3, "type": "line", "a": 8, "b": 9}, {"id": 7, "number": 4, "type": "line", "a": 7, "b": 6}], "constraints": [{"id": 1, "type": "fix", "point": 2}, {"id": 2, "type": "coincident", "a": 1, "b": 2}, {"id": 3, "number": 1, "type": "diameter", "curve": 1, "value": 50.0}, {"id": 4, "number": 2, "type": "diameter", "curve": 2, "value": 24.0}, {"id": 5, "type": "fix", "point": 4}, {"id": 6, "type": "fix", "point": 5}, {"id": 7, "type": "point_on", "point": 3, "curve": 3}, {"id": 14, "type": "tangent", "a": 5, "b": 1}, {"id": 15, "type": "tangent", "a": 5, "b": 2}, {"id": 16, "number": 1, "type": "distance", "a": 1, "b": 3, "value": 140.0}, {"id": 19, "type": "tangent_at", "a": 7, "b": 1, "point": 6}, {"id": 20, "type": "tangent_at", "a": 7, "b": 2, "point": 7}], "outlines": [{"id": 3, "curves": [1, 5, 2, 7]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [138, 160, 186],
      "visible": true
    },
    {
      "id": 2,
      "name": "Extrude 1",
      "extrude": {"sketch": 1, "height": 6.0, "both": true, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 3,
      "name": "Sketch 2",
      "pick_names": [null,{"faces":[{"item":2,"role":"side","curve":1},{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"Extrude 1 edge (Arc 1 / top)","curve_labels":["Arc 1",null],"ends":[[{"item":2,"role":"side","curve":4}],[{"item":2,"role":"side","curve":5}]]}],
      "sketch": {"plane": "xz", "datums": [5, null, null], "part_curves":[[1,2,2]], "next_ids": [6, 3, 5], "points": [{"id": 1, "at": [-1.5587531265737198e-13, 0.0]}, {"id": 2, "at": [2.3214285685661613, 24.891986048224467]}, {"id": 3, "at": [2.3214285685661493, -24.89198604822447]}, {"id": 4, "at": [-7.79376834337403e-14, -5.151955214245828e-16]}, {"id": 5, "at": [0.0, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "arc", "center": 1, "start": 2, "end": 3, "clockwise": false, "construction": true}, {"id": 2, "number": 1, "type": "circle", "center": 4, "radius": 25.0}], "constraints": [{"id": 1, "type": "fix", "point": 5}, {"id": 2, "type": "coincident", "a": 4, "b": 5}, {"id": 3, "type": "coincident", "a": 4, "b": 1}, {"id": 4, "number": 1, "type": "diameter", "curve": 2, "value": 50.0}], "outlines": [{"id": 4, "curves": [2]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 4,
      "name": "Extrude 2",
      "extrude": {"sketch": 3, "height": 20.0, "both": true, "draft": 0.0},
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
      "name": "Sketch 3",
      "pick_names": [null,{"faces":[{"item":2,"role":"side","curve":2},{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"Extrude 1 edge (Arc 2 / top)","curve_labels":["Arc 2",null],"ends":[[{"item":2,"role":"side","curve":4}],[{"item":2,"role":"side","curve":5}]]}],
      "sketch": {"plane": "xz", "part_curves":[[1,2,5]], "next_ids": [5, 3, 3], "points": [{"id": 1, "at": [109.99999999999974, 0.0]}, {"id": 2, "at": [110.87272727272706, 11.96822238711495]}, {"id": 3, "at": [110.87272727272706, -11.96822238711495]}, {"id": 4, "at": [109.99999999999974, 0.0]}], "curves": [{"id": 1, "number": 1, "type": "arc", "center": 1, "start": 2, "end": 3, "clockwise": true, "construction": true}, {"id": 2, "number": 1, "type": "circle", "center": 4, "radius": 12.0}], "constraints": [{"id": 1, "type": "coincident", "a": 4, "b": 1}, {"id": 2, "number": 1, "type": "diameter", "curve": 2, "value": 24.0}], "outlines": [{"id": 5, "curves": [2]}]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [122, 176, 176],
      "visible": true
    },
    {
      "id": 7,
      "name": "Extrude 3",
      "extrude": {"sketch": 6, "height": 14.0, "both": true, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [214, 194, 128],
      "visible": true
    },
    {
      "id": 8,
      "name": "Union 2",
      "combine": {"mode": "union", "inputs": [5, 7]},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 9,
      "name": "Hole 1",
      "pick_names": [{"faces":[{"item":4,"role":"top","parents":[{"item":4,"role":"outline 4","arity":0}]}],"description":"the top of Extrude 2","curve_labels":[null],"centred":true}],
      "hole": {"source": 16, "diameter": 22.0, "depth": null, "at": {"point": [8.881784197001252e-16, 10.0, -1.7763568394002505e-15], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 10,
      "name": "Hole 2",
      "pick_names": [{"faces":[{"item":7,"role":"top","parents":[{"item":7,"role":"outline 5","arity":0}]}],"description":"the top of Extrude 3","curve_labels":[null],"centred":true}],
      "hole": {"source": 9, "diameter": 12.0, "depth": null, "at": {"point": [109.99999999999974, 7.0, -5.5770553005242336e-15], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 11,
      "name": "Sketch 4",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"the top of Extrude 1","curve_labels":[null]},{"faces":[{"item":2,"role":"side","curve":1},{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"Extrude 1 edge (Arc 1 / top)","curve_labels":["Arc 1",null],"ends":[[],[{"item":2,"role":"side","curve":4}]],"split_junction":true},{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]},{"item":7,"role":"side","curve":2}],"description":"edge at Extrude 1 top / Extrude 3 Circle 1","curve_labels":[null,"Circle 1"],"ends":[[{"item":2,"role":"side","curve":4}],[{"item":2,"role":"side","curve":5}]]}],
      "sketch": {"plane": "xz", "datums": [9, null, null], "part_curves":[[1,2],[2,5]], "support":{"body":10,"origin":[0.0, 4.000000000000001, 0.0],"u":[1.0, 0.0, 0.0],"normal":[0.0, 1.0, 0.0],"separate":false}, "next_ids": [21, 9, 31], "points": [{"id": 1, "at": [5.329070518200751e-15, 0.0]}, {"id": 2, "at": [1.4545454545452776, 19.947037311858157]}, {"id": 3, "at": [20.0, 0.0]}, {"id": 4, "at": [109.99999999999976, 7.105427357601002e-15]}, {"id": 5, "at": [110.87272727272705, 11.968222387114892]}, {"id": 6, "at": [110.87272727272705, -11.968222387114878]}, {"id": 7, "at": [0.0, 0.0]}, {"id": 8, "at": [109.99999999999976, 7.105427357601002e-15]}, {"id": 9, "at": [0.0, 0.0]}, {"id": 10, "at": [39.99999999999999, 2.5837917664003695e-15]}, {"id": 11, "at": [69.99999999999999, 4.521635591200647e-15]}, {"id": 12, "at": [40.0, 5.000000000000003]}, {"id": 13, "at": [70.0, 5.000000000000004]}, {"id": 14, "at": [40.0, -4.999999999999997]}, {"id": 15, "at": [70.0, -4.999999999999996]}, {"id": 16, "at": [39.99999999999999, 2.5837917664003695e-15]}, {"id": 17, "at": [69.99999999999999, 4.521635591200647e-15]}, {"id": 18, "at": [54.999999999999986, 3.552713678800508e-15]}], "curves": [{"id": 1, "number": 1, "type": "arc", "center": 1, "start": 2, "end": 3, "clockwise": true, "construction": true}, {"id": 2, "number": 2, "type": "arc", "center": 4, "start": 5, "end": 6, "clockwise": false, "construction": true}, {"id": 3, "number": 1, "type": "line", "a": 7, "b": 8, "construction": true}, {"id": 4, "number": 3, "type": "arc", "center": 10, "start": 12, "end": 14, "clockwise": false}, {"id": 5, "number": 4, "type": "arc", "center": 11, "start": 15, "end": 13, "clockwise": false}, {"id": 6, "number": 2, "type": "line", "a": 13, "b": 12}, {"id": 7, "number": 3, "type": "line", "a": 14, "b": 15}, {"id": 8, "number": 4, "type": "line", "a": 16, "b": 17, "construction": true}], "constraints": [{"id": 1, "type": "horizontal", "curve": 3}, {"id": 2, "type": "fix", "point": 9}, {"id": 3, "type": "coincident", "a": 7, "b": 9}, {"id": 4, "type": "coincident", "a": 7, "b": 1}, {"id": 5, "type": "coincident", "a": 8, "b": 4}, {"id": 6, "type": "point_on", "point": 10, "curve": 3}, {"id": 7, "number": 1, "type": "diameter", "curve": 4, "value": 10.0}, {"id": 8, "type": "point_on", "point": 11, "curve": 3}, {"id": 9, "number": 2, "type": "diameter", "curve": 5, "value": 10.0}, {"id": 17, "type": "tangent", "a": 6, "b": 4}, {"id": 18, "type": "tangent", "a": 6, "b": 5}, {"id": 19, "type": "tangent", "a": 7, "b": 4}, {"id": 20, "type": "tangent", "a": 7, "b": 5}, {"id": 21, "type": "coincident", "a": 16, "b": 10}, {"id": 22, "type": "coincident", "a": 17, "b": 11}, {"id": 23, "type": "horizontal", "curve": 8}, {"id": 24, "type": "point_on", "point": 18, "curve": 3}, {"id": 26, "type": "midpoint", "point": 18, "curve": 3}, {"id": 27, "number": 1, "type": "distance", "a": 10, "b": 11, "value": 30.0}, {"id": 28, "number": 2, "type": "distance", "a": 18, "b": 10, "value": 15.0}], "outlines": [{"id": 8, "curves": [4, 7, 5, 6]}]},
      "position": [0.0, 4.0, 0.0],
      "rotation": [0.0, -0.0, 0.0],
      "color": [150, 178, 146],
      "visible": true
    },
    {
      "id": 12,
      "name": "Extrude 4",
      "extrude": {"sketch": 11, "height": -10.0, "both": false, "draft": 0.0},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 150, 152],
      "visible": true
    },
    {
      "id": 13,
      "name": "Cut 1",
      "combine": {"mode": "cut", "inputs": [10, 12], "end": "through_all", "negative_default": true},
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 14,
      "name": "Fillet 1",
      "pick_names": [{"faces":[{"item":2,"role":"side","curve":1},{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"Extrude 1 edge (Arc 1 / top)","curve_labels":["Arc 1",null],"ends":[[],[{"item":2,"role":"side","curve":4}]],"split_junction":true},{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]},{"item":7,"role":"side","curve":2}],"description":"edge at Extrude 1 top / Extrude 3 Circle 1","curve_labels":[null,"Circle 1"]},{"faces":[{"item":2,"role":"bottom","parents":[{"item":2,"role":"outline 3","arity":0}]},{"item":2,"role":"side","curve":1}],"description":"Extrude 1 edge (bottom / Arc 1)","curve_labels":[null,"Arc 1"],"ends":[[],[{"item":2,"role":"side","curve":4}]],"split_junction":true},{"faces":[{"item":2,"role":"bottom","parents":[{"item":2,"role":"outline 3","arity":0}]},{"item":7,"role":"side","curve":2}],"description":"edge at Extrude 1 bottom / Extrude 3 Circle 1","curve_labels":[null,"Circle 1"]}],
      "fillet": {"source": 13, "radius": 3.0, "edges": [[14.723717882471826, 4.0, -13.535587601481485], [97.99999999999976, 4.0, -1.8333098369349616e-15], [14.723717882471826, -4.0, -13.535587601481485], [97.99999999999976, -4.0, -3.848608980593278e-15]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 15,
      "name": "Chamfer 1",
      "pick_names": [{"faces":[{"item":4,"role":"top","parents":[{"item":4,"role":"outline 4","arity":0}]},{"item":9,"role":"wall"}],"description":"edge at Extrude 2 top / Hole 1 wall","curve_labels":[null,null]},{"faces":[{"item":4,"role":"bottom","parents":[{"item":4,"role":"outline 4","arity":0}]},{"item":9,"role":"wall"}],"description":"edge at Extrude 2 bottom / Hole 1 wall","curve_labels":[null,null]},{"faces":[{"item":7,"role":"top","parents":[{"item":7,"role":"outline 5","arity":0}]},{"item":10,"role":"wall"}],"description":"edge at Extrude 3 top / Hole 2 wall","curve_labels":[null,null]},{"faces":[{"item":7,"role":"bottom","parents":[{"item":7,"role":"outline 5","arity":0}]},{"item":10,"role":"wall"}],"description":"edge at Extrude 3 bottom / Hole 2 wall","curve_labels":[null,null]}],
      "chamfer": {"source": 14, "size": 1.0, "edges": [[-10.999999999999996, 10.0, -2.805864127623609e-16], [-10.999999999999996, -10.0, -1.505233211909714e-15], [103.99999999999974, 7.0, -6.773690370789686e-15], [103.99999999999974, -7.0, -7.630943130192834e-15]]},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    },
    {
      "id": 16,
      "name": "Hole 3",
      "pick_names": [{"faces":[{"item":2,"role":"top","parents":[{"item":2,"role":"outline 3","arity":0}]}],"description":"the top of Extrude 1","curve_labels":[null],"anchor":[70.0, 3.0, -8.0]}],
      "hole": {"source": 8, "diameter": 7.0, "depth": null, "at": {"point": [70.0, 3.0, -8.0], "normal": [0.0, 1.0, 0.0]}},
      "suppressed": false,
      "position": [0.0, 0.0, 0.0],
      "rotation": [0.0, 0.0, 0.0],
      "color": [204, 176, 136],
      "visible": true
    }
  ]
}
"##;

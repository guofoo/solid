from pathlib import Path
import os,subprocess as sp
r=Path(os.environ["R"])
root=r/"out"
s=Path("crates/model/src")
def part(source,a,b):
 return source[source.index(a):source.index(b,source.index(a))]
p=s/'document.rs'
doc=(r/'head'/p).read_text()
main=(r/'main'/p).read_text()
doc=doc.replace(part(doc,'        // A single face can be qualified','        pick.words(|face, curve|'),"")
doc=doc.replace(part(doc,'    /// An older Save drops the kinds','    /// The words of a stored pick'),part(main,'    /// What a saved pick holds','    /// The words of a stored pick'))
doc=doc.replace(part(doc,'        // A missing kind makes','        let owner = self.item(face.item)'),"")
doc=doc.replace("    /// Never replace an older file's only witness if a record is missing.\n","")
(root/p).write_text(doc)
p=s/'document/finish_edges.rs'
doc=(r/'main'/p).read_text().replace('                one.removed_owners = end.name.removed_owners.clone();','                one.removed_owners = end.name.removed_owners.clone();\n                one.removed_repeats = end.name.removed_repeats.clone();').replace('Some("a curve no longer in its sketch")))','Some("a curve no longer in its sketch"), None))')
(root/p).write_text(doc)
for path in ('file.rs','file/names.rs'):
 p=s/path
 (root/p).write_bytes(sp.check_output(['git','show','5e8369d7:'+str(p)]))
p=s/'document/sketch/references.rs'
a=(r/'head'/p).read_text()
a=a.replace('''        // A live bore alone cannot name a rim on a removed copy. Use the
        // same saved pick as the other dimensions and the rebuild notice.
        if name.faces.iter().any(|f| f.slots().iter().any(|&(id, _)| self.item(id).is_none())) {''','''        // Only a recorded copy needs the full edge in place of the live rim.
        if !name.removed_repeats.is_empty() {''')
(root/p).write_text(a)
p=s/'document/history.rs'
a=(r/'head'/p).read_text().replace('if pick.on_copy() { self.pick_description(pick) }','if !pick.removed_repeats.is_empty() { self.pick_description(pick) }')
(root/p).write_text(a)
p=s/'document/finish_edges.rs'
a=(root/p).read_text().replace('            Some(n) if self.pick_words_now(n).is_some() => n.description.clone(),','            Some(n) if !n.removed_repeats.is_empty() => self.pick_description(n),\n            Some(n) if self.pick_words_now(n).is_some() => n.description.clone(),')
(root/p).write_text(a)

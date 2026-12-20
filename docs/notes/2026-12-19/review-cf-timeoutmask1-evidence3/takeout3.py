import sys
V=sys.argv[1]; root=sys.argv[2]
M='crates/engine/src/mesh_engine.rs'
TA=('let timed_out = exact.timed_out() || (expired && stopped_for_time(&result));',)
RES_OLD='''let resolve_timed_out = worker_timed_out || matches!(
            &final_build,
            Err(e) if e.gave_up_for_time()
                || (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())
        );'''
G386=('if !matches!(e.kind, crate::BuildErrorKind::Cancelled) && timed_out && !stop() {','if timed_out && !stop() {')
G392=('Err(e) if resolve_timed_out || (!matches!(e.kind, crate::BuildErrorKind::Cancelled) && timed_out && !stop()) =>','Err(e) if resolve_timed_out || (timed_out && !stop()) =>')
G556=('Err(e) if !matches!(e.kind, crate::BuildErrorKind::Cancelled) && matches!(refinement, Refinement::TimedOut) && !stop() =>','Err(e) if matches!(refinement, Refinement::TimedOut) && !stop() =>')
TO1B=(RES_OLD,'let resolve_timed_out = worker_timed_out || (deadline.expired() && !stop());')
T={
 'E1':[(M,TA[0],'let timed_out = exact.timed_out() || expired;')],
 'E2':[(M,RES_OLD,'let resolve_timed_out = worker_timed_out || deadline.expired();')],
 'E3':[(M,'''            out
        }, stop));''','''            out
        }, &bounded_stop));''')],
 'E4':[(M,'Err(e) => matches!(e.kind, crate::BuildErrorKind::Cancelled) || e.gave_up_for_time(),','Err(_) => true,')],
 'to1':[(M,TA[0],'let timed_out = exact.timed_out() || expired;'),(M,)+TO1B],
 'to1a':[(M,TA[0],'let timed_out = expired;')],
 'to1b':[(M,)+TO1B],
 'to1c':[(M,'''            Err(e) if e.gave_up_for_time()
                || (matches!(e.kind, crate::BuildErrorKind::Cancelled) && deadline.expired() && !stop())''','''            Err(e) if e.gave_up_for_time()''')],
 'to3':[(M,)+G386,(M,)+G392,(M,)+G556],
 'to3a':[(M,)+G386],
 'to3b':[(M,)+G392],
 'to3c':[(M,)+G556],
 'c1':[(M,TA[0],'let timed_out = expired && stopped_for_time(&result);')],
 'c1b':[(M,'let worker_timed_out = self.exact.as_ref().is_some_and(crate::exact::Exact::timed_out);','let worker_timed_out = false;')],
 'c2':[('vendor/csg_brep_model/src/engine.rs','return Err(Diagnostic::new(DiagnosticKind::Cancelled, "The previous exact operation is still stopping."));','return Err(Diagnostic::new(DiagnosticKind::General, "The previous exact operation is still stopping."));'),
       ('vendor/csg_brep_model/src/engine.rs','return Err(Diagnostic::new(DiagnosticKind::TimedOut, "The previous exact operation is still stopping."));','return Err(Diagnostic::new(DiagnosticKind::General, "The previous exact operation is still stopping."));')],
 'c3':[('crates/engine/src/draft.rs','            return Err(BuildError::cancelled());\n        }\n        if edges','            return Err(BuildError::new("Build cancelled."));\n        }\n        if edges')],
}
for p,a,b in T[V]:
    f=root+'/'+p; s=open(f).read(); assert s.count(a)==1,(V,p,s.count(a)); open(f,'w').write(s.replace(a,b))
print('applied',V)

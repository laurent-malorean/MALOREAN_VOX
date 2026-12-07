//! Passage au fil principal : AppKit ne se touche que depuis lui. Les appels sont postés sur la file principale, dans
//! l'ordre, et jamais attendus ; si la boucle d'AppKit n'a pas encore démarré, ils attendent dans la file.
// exception: unsafe_code — le marqueur du fil principal est créé dans un travail de la file principale, qui tourne sur ce fil â revoir: 2027-03-01
#![expect(
    unsafe_code,
    reason = "marqueur du fil principal dans la file principale"
)]

use dispatch2::DispatchQueue;
use objc2::MainThreadMarker;

/// Poste `work` sur la file principale, sans l'attendre.
pub fn post(work: impl FnOnce(MainThreadMarker) + Send + 'static) {
    DispatchQueue::main().exec_async(move || {
        // SAFETY : la file principale exécute ses travaux sur le fil principal.
        let mtm = unsafe { MainThreadMarker::new_unchecked() };
        work(mtm);
    });
}

//! Nonblocking calls stay inside the rsmpi request scope.
// Keep both calls at the same site so the two paths always use identical
// partitions. Profiled requests complete inside the initiating scope.
macro_rules! exchange {
    ($times:expr, $kind:expr, $comm:expr, $blocking:ident, $immediate:ident, $send:expr, $recv:expr $(,)?) => {
        if $times.profile.is_some() {
            mpi::request::scope(|scope| {
                let start = std::time::Instant::now();
                let request = $comm.$immediate(scope, $send, $recv);
                let posted = std::time::Instant::now();
                request.wait_without_status();
                $times.completed($kind, start, posted);
            });
        } else {
            $times.call($kind, || $comm.$blocking($send, $recv));
        }
    };
}
pub(super) use exchange;

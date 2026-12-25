//! The factory of the capability of one connection.
//!
//! Pattern: Factory – `FilesService` hands every connection fs-rpc accepts the `FormSource` of the one `Guarded<FilesCore>` (rights
//! asked by `FilesRules` before every change and every read, never by this file). The caller is read by the system (`SO_PEERCRED`
//! on Unix); a connection whose caller the system does not tell is dropped by fs-rpc and reported to `refused`. Every admitted
//! connection acts for the one person of this installation (`FixedPerson`), the owner read once at the start.

use std::rc::Rc;

use fs_kernel_storage::StorageProvider;
use fs_kernel_types::PersonRef;
use fs_kernel_way::{Caller, CallerError};
use fs_rpc::{ActorOfConnection, FixedPerson, Guarded, OsUserIsPerson, PerConnection, Ports};

use crate::core::FilesCore;

/// The service: one provider behind one guarded core, one `FormSource` per connection.
pub struct FilesService<P: StorageProvider + 'static> {
    guarded: Guarded<FilesCore<P>>,
    refused: Rc<dyn Fn(&CallerError)>,
}

impl<P: StorageProvider + 'static> FilesService<P> {
    /// Serve `core`: every admitted connection is a person (the OS user of the service) acting for `owner`.
    ///
    /// # Panics
    /// Outside a `LocalSet`: `Guarded::new` starts the pump of the change feed as a local task.
    pub fn new(
        core: FilesCore<P>,
        owner: PersonRef,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self::with_actor(core, OsUserIsPerson, owner, refused)
    }

    /// [`new`](Self::new) with another source of "person or bot" (a test that shows a bot is refused).
    ///
    /// # Panics
    /// As [`new`](Self::new).
    pub fn with_actor(
        core: FilesCore<P>,
        actor: impl ActorOfConnection + 'static,
        owner: PersonRef,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self::guarding(core, Ports::new(actor, FixedPerson(owner)), refused)
    }

    /// Serve `core` behind the wrapper with the `ports` of a composition root (the one way `FormSource` leaves this module).
    ///
    /// # Panics
    /// As [`new`](Self::new).
    pub fn guarding(
        core: FilesCore<P>,
        ports: Ports,
        refused: impl Fn(&CallerError) + 'static,
    ) -> Self {
        Self {
            guarded: Guarded::new(core, ports),
            refused: Rc::new(refused),
        }
    }
}

impl<P: StorageProvider + 'static> PerConnection for FilesService<P> {
    fn bootstrap(&mut self, caller: &Caller) -> capnp::capability::Client {
        self.guarded.connect(caller).client
    }

    fn refused(&mut self, why: &CallerError) {
        (self.refused)(why);
    }
}

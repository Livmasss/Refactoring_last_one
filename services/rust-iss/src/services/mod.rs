pub mod iss_service;
pub mod osdr_service;
pub mod cache_service;
pub mod scheduler;

pub use iss_service::IssService;
pub use osdr_service::OsdrService;
pub use cache_service::CacheService;
pub use scheduler::TaskScheduler;

pub struct Services {
    pub iss: IssService,
    pub osdr: OsdrService,
    pub cache: CacheService,
}

impl Services {
    pub fn new(
        iss: IssService,
        osdr: OsdrService,
        cache: CacheService,
    ) -> Self {
        Services { iss, osdr, cache }
    }
}

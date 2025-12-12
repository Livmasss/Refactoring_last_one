pub mod iss_repo;
pub mod osdr_repo;
pub mod cache_repo;

pub use iss_repo::IssRepository;
pub use osdr_repo::OsdrRepository;
pub use cache_repo::CacheRepository;

pub struct Repositories {
    pub iss: IssRepository,
    pub osdr: OsdrRepository,
    pub cache: CacheRepository,
}

impl Repositories {
    pub fn new(
        iss: IssRepository,
        osdr: OsdrRepository,
        cache: CacheRepository,
    ) -> Self {
        Repositories { iss, osdr, cache }
    }
}

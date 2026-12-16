// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

mod common;

use krecipes_application::ratings::{score, RatingUseCases};
use krecipes_application::recipes::UtcClock;
use krecipes_application::repositories::{RepositoryError, Revision};
use krecipes_application::unit_of_work::UnitOfWork;
use krecipes_domain::identity::{RatingCriterionId, RecipeId};
use krecipes_domain::recipe::Recipe;
use krecipes_persistence::SqliteUnitOfWorkFactory;

const CREATED_AT: &str = "2026-12-15T10:00:00.000Z";
const UPDATED_AT: &str = "2026-12-15T11:00:00.000Z";

struct FixedClock(&'static str);
impl UtcClock for FixedClock {
    fn now_utc(&self) -> String {
        self.0.to_owned()
    }
}

fn id<T>(value: u64) -> T
where
    T: TryFrom<u64>,
    T::Error: std::fmt::Debug,
{
    T::try_from(value).expect("non-zero synthetic ID")
}

fn synthetic_recipe() -> Recipe {
    Recipe::new(
        id::<RecipeId>(90_001),
        "Synthetic rating recipe",
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .expect("valid synthetic recipe")
}

#[test]
fn add_edit_remove_and_reload_ratings_preserves_creation_metadata_and_aggregates() {
    let directory = common::TempDirectory::new("ratings-lifecycle");
    let database_path = directory.path().join("ratings.sqlite");
    let recipe = synthetic_recipe();
    let recipe_id = recipe.id();
    let taste_id: RatingCriterionId;
    let texture_id: RatingCriterionId;
    let first_id;

    {
        let factory =
            SqliteUnitOfWorkFactory::open(&database_path).expect("open synthetic database");
        factory
            .transaction(|session| session.recipes().insert(&recipe))
            .expect("save recipe");
        let create_clock = FixedClock(CREATED_AT);
        let use_cases = RatingUseCases::new(&factory, &create_clock);
        taste_id = use_cases
            .add_criterion("Taste")
            .expect("add Taste criterion")
            .id();
        assert!(
            use_cases.add_criterion(" taste ").is_err(),
            "criterion names are trimmed and case-insensitively unique"
        );
        texture_id = use_cases
            .add_criterion("Texture")
            .expect("add Texture criterion")
            .id();
        let first = use_cases
            .create(
                recipe_id,
                Some("Guest A".into()),
                Some("Balanced and fresh".into()),
                vec![score(taste_id, 4).unwrap(), score(texture_id, 5).unwrap()],
            )
            .expect("create first rating");
        first_id = first.rating().value().id();
        use_cases
            .create(
                recipe_id,
                Some("Guest B".into()),
                None,
                vec![score(taste_id, 3).unwrap()],
            )
            .expect("create second rating");

        let aggregate = use_cases
            .aggregate(recipe_id)
            .expect("aggregate saved ratings");
        assert_eq!(aggregate.average_hundredths(), Some(375));
        assert_eq!(
            aggregate.criterion(taste_id).unwrap().average_hundredths(),
            350
        );
        assert_eq!(aggregate.criterion(texture_id).unwrap().sample_count(), 1);

        let original = first.rating().value();
        let edited = krecipes_domain::ratings::Rating::new(
            original.id(),
            recipe_id,
            original.rater_label().map(str::to_owned),
            original.comment().map(str::to_owned),
            vec![score(taste_id, 5).unwrap(), score(texture_id, 4).unwrap()],
        )
        .expect("construct edited rating");
        let update_clock = FixedClock(UPDATED_AT);
        let editor = RatingUseCases::new(&factory, &update_clock);
        let next = editor
            .update(&edited, Revision::INITIAL)
            .expect("update rating");
        assert_eq!(next.get(), 2);
        assert!(matches!(
            editor.update(&edited, Revision::INITIAL),
            Err(RepositoryError::Conflict { .. })
        ));
        let updated = editor
            .list(recipe_id)
            .expect("reload ratings")
            .into_iter()
            .find(|record| record.rating().value().id() == first_id)
            .unwrap();
        assert_eq!(updated.created_at_utc(), CREATED_AT);
        assert_eq!(updated.updated_at_utc(), UPDATED_AT);

        let second = editor
            .list(recipe_id)
            .expect("list ratings")
            .into_iter()
            .find(|record| record.rating().value().id() != first_id)
            .unwrap();
        editor
            .remove(
                recipe_id,
                second.rating().value().id(),
                second.rating().revision(),
            )
            .expect("remove second rating");
        assert_eq!(
            editor.aggregate(recipe_id).unwrap().average_hundredths(),
            Some(450)
        );
    }

    {
        let reopened =
            SqliteUnitOfWorkFactory::open(&database_path).expect("reopen synthetic database");
        let clock = FixedClock(UPDATED_AT);
        let use_cases = RatingUseCases::new(&reopened, &clock);
        let records = use_cases
            .list(recipe_id)
            .expect("read persisted ratings after reopen");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].rating().value().id(), first_id);
        assert_eq!(records[0].rating().revision().get(), 2);
        assert_eq!(records[0].created_at_utc(), CREATED_AT);
        assert_eq!(records[0].updated_at_utc(), UPDATED_AT);
        assert_eq!(records[0].rating().value().rater_label(), Some("Guest A"));
    }
}

#[test]
fn rating_score_helper_rejects_values_outside_the_selected_scale() {
    let criterion = id::<RatingCriterionId>(1);
    assert!(score(criterion, 1).is_ok());
    assert!(score(criterion, 5).is_ok());
    assert!(score(criterion, 0).is_err());
    assert!(score(criterion, 6).is_err());
}

#[test]
fn an_unrated_recipe_has_no_numeric_average() {
    let directory = common::TempDirectory::new("ratings-empty");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("ratings.sqlite"))
        .expect("open synthetic database");
    let recipe = synthetic_recipe();
    factory
        .transaction(|session| session.recipes().insert(&recipe))
        .expect("save recipe");
    let clock = FixedClock(CREATED_AT);
    let use_cases = RatingUseCases::new(&factory, &clock);
    let aggregate = use_cases
        .aggregate(recipe.id())
        .expect("aggregate empty ratings");
    assert_eq!(aggregate.rating_count(), 0);
    assert_eq!(aggregate.average_hundredths(), None);
    assert!(aggregate.criteria().is_empty());
}

#[test]
fn score_records_are_not_shared_between_ratings() {
    let directory = common::TempDirectory::new("ratings-isolation");
    let factory = SqliteUnitOfWorkFactory::open(directory.path().join("ratings.sqlite"))
        .expect("open synthetic database");
    let recipe = synthetic_recipe();
    factory
        .transaction(|session| session.recipes().insert(&recipe))
        .expect("save recipe");
    let clock = FixedClock(CREATED_AT);
    let use_cases = RatingUseCases::new(&factory, &clock);
    let criterion = use_cases
        .add_criterion("Presentation")
        .expect("add criterion")
        .id();
    let rating = use_cases
        .create(recipe.id(), None, None, vec![score(criterion, 2).unwrap()])
        .expect("create rating");
    use_cases
        .remove(
            recipe.id(),
            rating.rating().value().id(),
            rating.rating().revision(),
        )
        .expect("remove rating");
    let connection = rusqlite::Connection::open(directory.path().join("ratings.sqlite"))
        .expect("open synthetic database for score count");
    let score_rows: i64 = connection
        .query_row("SELECT COUNT(*) FROM rating_scores", [], |row| row.get(0))
        .expect("count removed rating scores");
    assert_eq!(score_rows, 0);
}

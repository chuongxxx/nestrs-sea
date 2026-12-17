# Declared entity schema inheritance — development proposal

Target macro repository: `nestrust/nestrs-sea-macros`, commit `da0dcc2846264492660f8d979de86faa9f194dbc`.
The linked account has no accessible macro fork. Apply the enclosed patch to
a fork of that repository, not to Business BE. This branch is a development
integration proposal, not a release candidate; its CI tests the patch via a
local crate override only inside this upstream-crate development checkout.
Do not merge or publish this branch with that temporary override.

The new `EntityBase` attribute declares an abstract column schema. An
`Entity(..., extends = BasePath)` derives the actual flat SeaORM column model
from that declaration; `EntityBase(extends = BasePath)` supports a hierarchy.
Existing `base_entity = true` usage is unchanged. A base must have named fields;
use fully qualified field types for cross-crate use. Duplicate inherited fields
are rejected by Rust. Version/slug column declarations do not by themselves
implement optimistic locking or normalization; retain explicit business
transactions and migration constraints.

The integration test is in tests/declared_entity_base.rs. After the macro
change passes review and is published, pin the published macro version in
nestrs-sea, re-export EntityBase, release Sea, then migrate Business models.

---
title: Schema introspection
weight: 9
---

`SchemaRegistry` is the entry point for anything that needs to reason about dataset shapes at runtime, for example an LLM driven natural language to SoQL pipeline that has to know which fields exist, how they are typed and which values they accept.

```rust
use rdw_opendata::schema::SchemaRegistry;
use rdw_opendata::DatasetId;

let schema = SchemaRegistry::new().get(DatasetId::RegisteredVehicles);

for field in schema.exposed_fields() {
    // field.variant  : "CommercialName"
    // field.rdw_key  : "handelsbenaming"
    // field.property : "commercial_name"
    // field.cast     : CastType
    // field.vocabulary: Option<ValueVocabulary>
    let _ = (field.variant, field.rdw_key, field.property, field.cast);
}

for field in schema.fields_with_vocabulary() {
    let vocabulary = field.vocabulary.unwrap();
    // vocabulary.values     : &[&str]
    // vocabulary.exhaustive : true means the full known set, false means examples
    let _ = (vocabulary.values, vocabulary.exhaustive);
}
```

`ValueVocabulary::closed` marks small Dutch code lists (vehicle type, colors) whose full set is known. `ValueVocabulary::examples` marks fields like brand and commercial name where the list is too large to enumerate and consumers get a curated sample to anchor prompts or autocompletion.

The library never enforces a vocabulary while hydrating: RDW occasionally introduces new values and a strict cast would turn that into a crash. Treat `exhaustive` as a hint, not a contract.

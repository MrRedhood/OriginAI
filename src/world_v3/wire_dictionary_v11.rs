//! Frozen v11 persistence-wire dictionary. Only Serde STRUCT field keys are
//! encoded; arbitrary maps (including string/number keys), enum names and
//! strings are unchanged. Typed deserialization resolves aliases directly,
//! never building a key-expanded JSON stream or generic Value tree.
//! Not a general-purpose Serde codec: internally tagged/untagged fields must
//! be covered by full schema round-trip before enabling a new state version.
use serde::de::{
    self, DeserializeOwned, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess,
    Visitor,
};
use serde::ser::{
    SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
    SerializeTupleStruct, SerializeTupleVariant,
};
#[cfg(test)]
use serde::Deserialize;
use serde::{Deserializer, Serialize, Serializer};
use std::{
    fmt,
    io::{Read, Write},
};

macro_rules! dictionary{
    ($($field:literal => $alias:literal,)*)=>{
        fn encode_key(key:&'static str)->&'static str{match key{$($field=>$alias,)*_=>key}}
        fn decode_key(key:&str)->Option<&'static str>{match key{$($alias=>Some($field),)*_=>None}}
        #[cfg(test)]
        const DICTIONARY:&[(&str,&str)]=&[$(($field,$alias),)*];
    }
}
dictionary! {
    "significance" => "~0",
    "confidence" => "~1",
    "occurrences" => "~2",
    "kind" => "~3",
    "other" => "~4",
    "place" => "~5",
    "first" => "~6",
    "last" => "~7",
    "position" => "~8",
    "first_day" => "~9",
    "last_day" => "~A",
    "learned_from" => "~B",
    "last_contact" => "~C",
    "cognition_steps" => "~D",
    "lessons_received" => "~E",
    "personality" => "~F",
    "emotions" => "~G",
    "history" => "~H",
    "facts" => "~I",
    "transitions" => "~J",
    "entries" => "~K",
    "curiosity" => "~L",
    "courage" => "~M",
    "sociability" => "~N",
    "empathy" => "~O",
    "cooperation" => "~P",
    "independence" => "~Q",
    "ambition" => "~R",
    "patience" => "~S",
    "adaptability" => "~T",
    "risk_tolerance" => "~U",
    "sensitivity" => "~V",
    "trust_disposition" => "~W",
    "happiness" => "~X",
    "sadness" => "~Y",
    "fear" => "~Z",
    "anger" => "~a",
    "stress" => "~b",
    "hope" => "~c",
    "trust" => "~d",
    "loneliness" => "~e",
    "grief" => "~f",
    "age_years" => "~g",
    "destination" => "~h",
    "inventory" => "~i",
    "fatigue" => "~j",
    "health" => "~k",
    "hunger" => "~l",
    "thirst" => "~m",
    "last_update" => "~n",
    "medical" => "~o",
    "last_travel_offer" => "~p",
    "cognition_v4" => "~q",
    "relationship" => "~r",
    "relationships" => "~s",
    "familiarity" => "~t",
    "friendship" => "~u",
    "respect" => "~v",
    "conflicts" => "~w",
    "rivalry" => "~x",
    "death_known" => "~y",
    "peer" => "~z",
    "last_completed" => "~00",
    "last_interrupted" => "~01",
    "purpose" => "~02",
    "recent_social" => "~03",
    "last_adaptation" => "~04",
    "last_death" => "~05",
    "plan_switches" => "~06",
    "failed_goal" => "~07",
    "retry_after" => "~08",
    "migration" => "~09",
    "migration_offer" => "~0A",
    "known_settlements" => "~0B",
    "tier_transitions" => "~0C",
    "alternative" => "~0D",
    "evaluated_day" => "~0E",
    "start_day" => "~0F",
    "review_day" => "~0G",
    "partner" => "~0H",
    "progress" => "~0I",
    "required" => "~0J",
    "attempts" => "~0K",
    "status" => "~0L",
    "outcome" => "~0M",
    "injury" => "~0N",
    "illness" => "~0O",
    "effects" => "~0P",
    "hunger_damage" => "~0Q",
    "thirst_damage" => "~0R",
    "exposure_damage" => "~0S",
    "new_injury" => "~0T",
    "new_illness" => "~0U",
    "health_recovered" => "~0V",
    "medicine_used" => "~0W",
    "romantic_drive" => "~0X",
    "parenthood_drive" => "~0Y",
    "parents" => "~0Z",
    "birth_day" => "~0a",
    "guardians" => "~0b",
    "former_guardians" => "~0c",
    "romance" => "~0d",
    "last_abuse" => "~0e",
    "first_contact" => "~0f",
    "choice_day" => "~0g",
    "parenthood_day" => "~0h",
    "commitment_day" => "~0i",
    "appearance_seed" => "~0j",
    "founder_lineage_mask" => "~0k",
    "physical" => "~0l",
    "temperament" => "~0m",
    "genome" => "~0n",
    "role" => "~0o",
    "meetings" => "~0p",
    "attraction" => "~0q",
    "affection" => "~0r",
    "choice" => "~0s",
    "parenthood" => "~0t",
    "commitment" => "~0u",
    "seed" => "~0v",
    "scenario" => "~0w",
    "next_id" => "~0x",
    "entities" => "~0y",
    "living_humans" => "~0z",
    "chunks" => "~10",
    "consumed" => "~11",
    "gathered" => "~12",
    "pending_days" => "~13",
    "cursor" => "~14",
    "renewal" => "~15",
    "next_settlement_id" => "~16",
    "settlements" => "~17",
    "memberships" => "~18",
    "lod_config" => "~19",
    "tasks_v4" => "~1A",
    "aggregation_v4" => "~1B",
    "humans_v5" => "~1C",
    "pregnancy_v5" => "~1D",
    "economy_v6" => "~1E",
    "governance_v7" => "~1F",
    "science_v8" => "~1G",
    "transport_v8" => "~1H",
    "resilience_v9" => "~1I",
    "cargo_v10" => "~1J",
    "record_budget_v10" => "~1K",
    "max_lifetime_records" => "~1L",
    "available" => "~1M",
    "capacity" => "~1N",
    "completed_day" => "~1O",
    "posted_day" => "~1P",
    "ended_day" => "~1Q",
    "receiver_present" => "~1R",
    "contact_day" => "~1S",
    "observed_day" => "~1T",
    "last_offer" => "~1U",
    "autonomous" => "~1V",
    "settlement" => "~1W",
    "source" => "~1X",
    "amount" => "~1Y",
    "resource" => "~1Z",
    "route_steps" => "~1a",
    "consent" => "~1b",
    "ended_position" => "~1c",
    "end_position" => "~1d",
    "living" => "~1e",
    "daily" => "~1f",
    "regions" => "~1g",
    "planet" => "~1h",
    "event_counts" => "~1i",
    "next_event" => "~1j",
    "next_job" => "~1k",
    "labor" => "~1l",
    "population" => "~1m",
    "storage" => "~1n",
    "shelter" => "~1o",
    "structural_inputs" => "~1p",
    "raw_spoiled" => "~1q",
    "raw_processed" => "~1r",
    "potable_consumed" => "~1s",
    "cultivated_food" => "~1t",
    "food_exposure" => "~1u",
    "last_spoil_day" => "~1v",
    "spoiled_food" => "~1w",
    "disease" => "~1x",
    "ecology" => "~1y",
    "vegetation" => "~1z",
    "wildlife_support" => "~20",
    "harvested_since" => "~21",
    "damage" => "~22",
    "recovery" => "~23",
    "active" => "~24",
    "delivered" => "~25",
    "contacts" => "~26",
    "jobs" => "~27",
    "name" => "~28",
    "species" => "~29",
    "life" => "~2A",
    "route" => "~2B",
    "mind" => "~2C",
    "skill" => "~2D",
    "lod" => "~2E",
    "goal" => "~2F",
    "cause" => "~2G",
    "score" => "~2H",
    "margin" => "~2I",
    "target" => "~2J",
    "plan" => "~2K",
    "tier" => "~2L",
    "day" => "~2M",
    "next" => "~2N",
}

// Encode recursively but never alter a user's arbitrary map key.
struct Encoded<'a, T: ?Sized>(&'a T);
impl<T: Serialize + ?Sized> Serialize for Encoded<'_, T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(Encode(s))
    }
}
struct Encode<S>(S);
struct Seq<S>(S);
struct Map<S>(S);
struct Struct<S>(S);
macro_rules! primitive_serializer{
    ($($f:ident:$t:ty),*)=>{$(
        fn $f(self,value:$t)->Result<Self::Ok,Self::Error>{self.0.$f(value)}
    )*}
}
impl<S: Serializer> Serializer for Encode<S> {
    type Ok = S::Ok;
    type Error = S::Error;
    type SerializeSeq = Seq<S::SerializeSeq>;
    type SerializeTuple = Seq<S::SerializeTuple>;
    type SerializeTupleStruct = Seq<S::SerializeTupleStruct>;
    type SerializeTupleVariant = Seq<S::SerializeTupleVariant>;
    type SerializeMap = Map<S::SerializeMap>;
    type SerializeStruct = Struct<S::SerializeStruct>;
    type SerializeStructVariant = Struct<S::SerializeStructVariant>;
    primitive_serializer!(serialize_bool:bool,serialize_i8:i8,serialize_i16:i16,serialize_i32:i32,serialize_i64:i64,serialize_i128:i128,
        serialize_u8:u8,serialize_u16:u16,serialize_u32:u32,serialize_u64:u64,serialize_u128:u128,serialize_f32:f32,serialize_f64:f64,serialize_char:char,serialize_str:&str,serialize_bytes:&[u8]);
    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_none()
    }
    fn serialize_some<T: Serialize + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_some(&Encoded(v))
    }
    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_unit()
    }
    fn serialize_unit_struct(self, name: &'static str) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_unit_struct(name)
    }
    fn serialize_unit_variant(
        self,
        name: &'static str,
        i: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_unit_variant(name, i, variant)
    }
    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        self.0.serialize_newtype_struct(name, &Encoded(v))
    }
    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        i: u32,
        variant: &'static str,
        v: &T,
    ) -> Result<Self::Ok, Self::Error> {
        self.0
            .serialize_newtype_variant(name, i, variant, &Encoded(v))
    }
    fn serialize_seq(self, len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        self.0.serialize_seq(len).map(Seq)
    }
    fn serialize_tuple(self, len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        self.0.serialize_tuple(len).map(Seq)
    }
    fn serialize_tuple_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        self.0.serialize_tuple_struct(name, len).map(Seq)
    }
    fn serialize_tuple_variant(
        self,
        name: &'static str,
        i: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        self.0
            .serialize_tuple_variant(name, i, variant, len)
            .map(Seq)
    }
    fn serialize_map(self, len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        self.0.serialize_map(len).map(Map)
    }
    fn serialize_struct(
        self,
        name: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        self.0.serialize_struct(name, len).map(Struct)
    }
    fn serialize_struct_variant(
        self,
        name: &'static str,
        i: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        self.0
            .serialize_struct_variant(name, i, variant, len)
            .map(Struct)
    }
    fn collect_str<T: fmt::Display + ?Sized>(self, v: &T) -> Result<Self::Ok, Self::Error> {
        self.0.collect_str(v)
    }
    fn is_human_readable(&self) -> bool {
        self.0.is_human_readable()
    }
}
macro_rules! sequence_impl {
    ($trait:ident,$method:ident) => {
        impl<S: $trait> $trait for Seq<S> {
            type Ok = S::Ok;
            type Error = S::Error;
            fn $method<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
                self.0.$method(&Encoded(v))
            }
            fn end(self) -> Result<Self::Ok, Self::Error> {
                self.0.end()
            }
        }
    };
}
sequence_impl!(SerializeSeq, serialize_element);
sequence_impl!(SerializeTuple, serialize_element);
sequence_impl!(SerializeTupleStruct, serialize_field);
sequence_impl!(SerializeTupleVariant, serialize_field);
impl<S: SerializeMap> SerializeMap for Map<S> {
    type Ok = S::Ok;
    type Error = S::Error;
    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Self::Error> {
        self.0.serialize_key(key)
    }
    fn serialize_value<T: Serialize + ?Sized>(&mut self, v: &T) -> Result<(), Self::Error> {
        self.0.serialize_value(&Encoded(v))
    }
    fn serialize_entry<K: Serialize + ?Sized, V: Serialize + ?Sized>(
        &mut self,
        key: &K,
        v: &V,
    ) -> Result<(), Self::Error> {
        self.0.serialize_entry(key, &Encoded(v))
    }
    fn end(self) -> Result<Self::Ok, Self::Error> {
        self.0.end()
    }
}
macro_rules! struct_impl {
    ($trait:ident) => {
        impl<S: $trait> $trait for Struct<S> {
            type Ok = S::Ok;
            type Error = S::Error;
            fn serialize_field<T: Serialize + ?Sized>(
                &mut self,
                key: &'static str,
                v: &T,
            ) -> Result<(), Self::Error> {
                self.0.serialize_field(encode_key(key), &Encoded(v))
            }
            fn skip_field(&mut self, key: &'static str) -> Result<(), Self::Error> {
                self.0.skip_field(encode_key(key))
            }
            fn end(self) -> Result<Self::Ok, Self::Error> {
                self.0.end()
            }
        }
    };
}
struct_impl!(SerializeStruct);
struct_impl!(SerializeStructVariant);

// Decode aliases at typed struct keys and enforce collection counts during
// streaming parse, before an oversized collection can allocate every element.
// The largest legitimate spatial-10 collection is the aggregate region map:
// 2*MAX_POPULATION + MAX_MODIFIED_CHUNKS + 10,000. More specific schema limits
// below match the frozen actual v10 authoritative validators.
const WIRE_COLLECTION_LIMIT: usize =
    2 * super::MAX_POPULATION + super::MAX_MODIFIED_CHUNKS + 10_000;
fn member_limit(name: &str, field: &str) -> usize {
    match (name, field) {
        ("WorldV3", "entities") => super::MAX_SYNTHETIC_RECORDS_V10,
        ("WorldV3", "living" | "memberships") => super::MAX_POPULATION,
        ("WorldV3", "chunks") => super::MAX_MODIFIED_CHUNKS,
        ("WorldV3", "settlements") => 10_000,
        ("Entity", "route") => 96,
        ("History", "entries") => crate::mind::MEMORY_LIMIT,
        ("SpatialMind", "facts") => 24,
        ("CognitionV4", "relationships" | "known_settlements") => 8,
        ("MigrationV4", "remaining") => 65,
        ("HumanProfileV5", "guardians") => 2,
        ("HumanProfileV5", "former_guardians") => 8,
        ("HumanProfileV5", "romance") => 4,
        ("PregnancyWorldV5", "records") => 2 * super::MAX_POPULATION,
        ("CargoBookV10", "jobs" | "active" | "contacts" | "last_offer") => 20_000,
        ("TrailNetworkV8", "edges") => 32_768,
        ("ScienceV8", "expeditions") => 20_000,
        ("ScienceV8", "research") => 10_000,
        ("EconomyV6", "jobs") => 20_000,
        ("SettlementAutonomyV11", "sites") => 10_000,
        ("InundationV12", "records") => 10_000,
        ("MedicalAidV13", "donors") => super::MAX_SYNTHETIC_RECORDS_V10,
        ("MedicalAidV13", "recent") => 256,
        ("AutoBarterV14", "last_maker") => 10_000,
        ("RationsV15", "settlements") => 10_000,
        ("RationsV15", "recent") => 256,
        ("ShelterV16", "sites") => 10_000,
        ("ShelterUseV16", "claims") => 4,
        ("DiffusionV17", "sites") => 10_000,
        ("DemandCargoV18", "contacts" | "links") => 20_000,
        ("ProficiencyV19", "profiles") => 60_000,
        ("SoilV20", "sites") => 10_000,
        _ => WIRE_COLLECTION_LIMIT,
    }
}
struct Decode<D> {
    inner: D,
    limit: usize,
}
impl<D> Decode<D> {
    fn new(inner: D) -> Self {
        Self {
            inner,
            limit: WIRE_COLLECTION_LIMIT,
        }
    }
    fn limited(inner: D, limit: usize) -> Self {
        Self { inner, limit }
    }
}
struct WrappedVisitor<V> {
    inner: V,
    fields: Option<&'static [&'static str]>,
    struct_name: Option<&'static str>,
    limit: usize,
}
impl<V> WrappedVisitor<V> {
    fn plain(inner: V, limit: usize) -> Self {
        Self {
            inner,
            fields: None,
            struct_name: None,
            limit,
        }
    }
    fn fields(inner: V, name: Option<&'static str>, fields: &'static [&'static str]) -> Self {
        Self {
            inner,
            fields: Some(fields),
            struct_name: name,
            limit: fields.len(),
        }
    }
}
struct WrappedSeed<S> {
    inner: S,
    limit: usize,
}
impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for WrappedSeed<S> {
    type Value = S::Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        self.inner.deserialize(Decode::limited(d, self.limit))
    }
}
struct RejectSeed;
impl<'de> DeserializeSeed<'de> for RejectSeed {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, _d: D) -> Result<(), D::Error> {
        Err(de::Error::custom(
            "dictionary collection item limit exceeded",
        ))
    }
}
struct FieldSeed<'a, S> {
    inner: S,
    fields: &'static [&'static str],
    selected: &'a mut Option<&'static str>,
}
struct FieldVisitor<'a, S> {
    inner: S,
    fields: &'static [&'static str],
    selected: &'a mut Option<&'static str>,
}
impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for FieldSeed<'_, S> {
    type Value = S::Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        d.deserialize_identifier(FieldVisitor {
            inner: self.inner,
            fields: self.fields,
            selected: self.selected,
        })
    }
}
impl<'de, S: DeserializeSeed<'de>> Visitor<'de> for FieldVisitor<'_, S> {
    type Value = S::Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a typed struct field or known dictionary alias")
    }
    fn visit_str<E: de::Error>(self, key: &str) -> Result<Self::Value, E> {
        let field = if key.starts_with('~') {
            let original =
                decode_key(key).ok_or_else(|| E::custom("unknown dictionary field alias"))?;
            if !self.fields.contains(&original) {
                return Err(E::custom("dictionary alias not valid in this struct"));
            }
            original
        } else {
            key
        };
        *self.selected = self.fields.iter().copied().find(|&x| x == field);
        self.inner
            .deserialize(de::value::StrDeserializer::<E>::new(field))
    }
    fn visit_borrowed_str<E: de::Error>(self, key: &'de str) -> Result<Self::Value, E> {
        self.visit_str(key)
    }
    fn visit_string<E: de::Error>(self, key: String) -> Result<Self::Value, E> {
        self.visit_str(&key)
    }
}
struct WrappedSeq<A> {
    inner: A,
    count: usize,
    limit: usize,
}
impl<'de, A: SeqAccess<'de>> SeqAccess<'de> for WrappedSeq<A> {
    type Error = A::Error;
    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        if self.count >= self.limit {
            return match self.inner.next_element_seed(RejectSeed)? {
                None => Ok(None),
                Some(()) => Err(de::Error::custom("dictionary sequence limit exceeded")),
            };
        }
        let v = self.inner.next_element_seed(WrappedSeed {
            inner: seed,
            limit: WIRE_COLLECTION_LIMIT,
        })?;
        if v.is_some() {
            self.count += 1;
        }
        Ok(v)
    }
    fn size_hint(&self) -> Option<usize> {
        self.inner
            .size_hint()
            .map(|n| n.min(self.limit.saturating_sub(self.count)))
    }
}
struct WrappedMap<A> {
    inner: A,
    fields: Option<&'static [&'static str]>,
    struct_name: Option<&'static str>,
    selected: Option<&'static str>,
    count: usize,
    limit: usize,
}
impl<'de, A: MapAccess<'de>> MapAccess<'de> for WrappedMap<A> {
    type Error = A::Error;
    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        if self.count >= self.limit {
            return match self.inner.next_key_seed(RejectSeed)? {
                None => Ok(None),
                Some(()) => Err(de::Error::custom("dictionary map limit exceeded")),
            };
        }
        self.selected = None;
        let v = match self.fields {
            Some(fields) => self.inner.next_key_seed(FieldSeed {
                inner: seed,
                fields,
                selected: &mut self.selected,
            })?,
            None => self.inner.next_key_seed(seed)?,
        };
        if v.is_some() {
            self.count += 1;
        }
        Ok(v)
    }
    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let limit = self
            .struct_name
            .zip(self.selected)
            .map_or(WIRE_COLLECTION_LIMIT, |(name, field)| {
                member_limit(name, field)
            });
        self.inner
            .next_value_seed(WrappedSeed { inner: seed, limit })
    }
    fn size_hint(&self) -> Option<usize> {
        self.inner
            .size_hint()
            .map(|n| n.min(self.limit.saturating_sub(self.count)))
    }
}
struct WrappedEnum<A> {
    inner: A,
    limit: usize,
}
struct WrappedVariant<A> {
    inner: A,
    limit: usize,
}
impl<'de, A: EnumAccess<'de>> EnumAccess<'de> for WrappedEnum<A> {
    type Error = A::Error;
    type Variant = WrappedVariant<A::Variant>;
    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, Self::Variant), Self::Error> {
        let (v, a) = self.inner.variant_seed(seed)?;
        Ok((
            v,
            WrappedVariant {
                inner: a,
                limit: self.limit,
            },
        ))
    }
}
impl<'de, A: VariantAccess<'de>> VariantAccess<'de> for WrappedVariant<A> {
    type Error = A::Error;
    fn unit_variant(self) -> Result<(), Self::Error> {
        self.inner.unit_variant()
    }
    fn newtype_variant_seed<T: DeserializeSeed<'de>>(
        self,
        seed: T,
    ) -> Result<T::Value, Self::Error> {
        self.inner.newtype_variant_seed(WrappedSeed {
            inner: seed,
            limit: self.limit,
        })
    }
    fn tuple_variant<V: Visitor<'de>>(self, len: usize, v: V) -> Result<V::Value, Self::Error> {
        self.inner
            .tuple_variant(len, WrappedVisitor::plain(v, self.limit.min(len)))
    }
    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .struct_variant(fields, WrappedVisitor::fields(v, None, fields))
    }
}
macro_rules! primitive_visitor{
    ($($f:ident:$t:ty),*)=>{$(
        fn $f<E:de::Error>(self,v:$t)->Result<Self::Value,E>{self.inner.$f(v)}
    )*}
}
impl<'de, V: Visitor<'de>> Visitor<'de> for WrappedVisitor<V> {
    type Value = V::Value;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.expecting(f)
    }
    primitive_visitor!(visit_bool:bool,visit_i8:i8,visit_i16:i16,visit_i32:i32,visit_i64:i64,visit_i128:i128,
        visit_u8:u8,visit_u16:u16,visit_u32:u32,visit_u64:u64,visit_u128:u128,visit_f32:f32,visit_f64:f64,
        visit_char:char,visit_str:&str,visit_borrowed_str:&'de str,visit_string:String,visit_bytes:&[u8],visit_borrowed_bytes:&'de [u8],visit_byte_buf:Vec<u8>);
    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        self.inner.visit_none()
    }
    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        self.inner.visit_unit()
    }
    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        self.inner.visit_some(Decode::limited(d, self.limit))
    }
    fn visit_newtype_struct<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
        self.inner
            .visit_newtype_struct(Decode::limited(d, self.limit))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
        self.inner.visit_seq(WrappedSeq {
            inner: a,
            count: 0,
            limit: self.limit,
        })
    }
    fn visit_map<A: MapAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
        self.inner.visit_map(WrappedMap {
            inner: a,
            fields: self.fields,
            struct_name: self.struct_name,
            selected: None,
            count: 0,
            limit: self.limit,
        })
    }
    fn visit_enum<A: EnumAccess<'de>>(self, a: A) -> Result<Self::Value, A::Error> {
        self.inner.visit_enum(WrappedEnum {
            inner: a,
            limit: self.limit,
        })
    }
}
macro_rules! simple_deserializer{
    ($($f:ident),*)=>{$(
        fn $f<V:Visitor<'de>>(self,v:V)->Result<V::Value,Self::Error>{self.inner.$f(WrappedVisitor::plain(v,self.limit))}
    )*}
}
impl<'de, D: Deserializer<'de>> Deserializer<'de> for Decode<D> {
    type Error = D::Error;
    simple_deserializer!(
        deserialize_any,
        deserialize_bool,
        deserialize_i8,
        deserialize_i16,
        deserialize_i32,
        deserialize_i64,
        deserialize_i128,
        deserialize_u8,
        deserialize_u16,
        deserialize_u32,
        deserialize_u64,
        deserialize_u128,
        deserialize_f32,
        deserialize_f64,
        deserialize_char,
        deserialize_str,
        deserialize_string,
        deserialize_bytes,
        deserialize_byte_buf,
        deserialize_option,
        deserialize_unit,
        deserialize_seq,
        deserialize_map,
        deserialize_identifier,
        deserialize_ignored_any
    );
    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_unit_struct(name, WrappedVisitor::plain(v, self.limit))
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_newtype_struct(name, WrappedVisitor::plain(v, self.limit))
    }
    fn deserialize_tuple<V: Visitor<'de>>(self, len: usize, v: V) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_tuple(len, WrappedVisitor::plain(v, self.limit.min(len)))
    }
    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        len: usize,
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner.deserialize_tuple_struct(
            name,
            len,
            WrappedVisitor::plain(v, self.limit.min(len)),
        )
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_struct(name, fields, WrappedVisitor::fields(v, Some(name), fields))
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        v: V,
    ) -> Result<V::Value, Self::Error> {
        self.inner
            .deserialize_enum(name, variants, WrappedVisitor::plain(v, self.limit))
    }
    fn is_human_readable(&self) -> bool {
        self.inner.is_human_readable()
    }
}
pub(super) fn write_dictionary_json<W: Write, T: Serialize + ?Sized>(
    writer: W,
    value: &T,
) -> serde_json::Result<()> {
    let mut serializer = serde_json::Serializer::new(writer);
    value.serialize(Encode(&mut serializer))
}
pub(super) fn read_dictionary_json<R: Read, T: DeserializeOwned>(
    reader: R,
) -> serde_json::Result<T> {
    let mut d = serde_json::Deserializer::from_reader(reader);
    let value = T::deserialize(Decode::new(&mut d))?;
    d.end()?;
    Ok(value)
}

// Probe actual spatial snapshot as-is without changing its schema/hash.
#[derive(Default)]
struct Count(u64);
impl Write for Count {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0 = self
            .0
            .checked_add(b.len() as u64)
            .ok_or_else(|| std::io::Error::other("dictionary byte count overflow"))?;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
impl super::WorldV3 {
    /// Exact encoded dictionary JSON bytes; debug/benchmark only, no mutation.
    /// No retained serialized buffer, no change to canonical state hash.
    pub fn dictionary_raw_bytes_v11(&self) -> Result<u64, super::V3Error> {
        self.dictionary_bytes_for(10)
    }
    pub fn dictionary_raw_bytes_spatial_v11(&self) -> Result<u64, super::V3Error> {
        self.dictionary_bytes_for(11)
    }
    fn dictionary_bytes_for(&self, version: u32) -> Result<u64, super::V3Error> {
        if self.spatial_version() != version {
            return Err(super::V3Error::Invalid);
        }
        let s = super::SnapshotV3Ref {
            version,
            state: self,
            hash: self.hash()?,
        };
        let mut count = Count::default();
        write_dictionary_json(&mut count, &s).map_err(|_| super::V3Error::BadSave)?;
        Ok(count.0)
    }
}
#[cfg(test)]
mod tests {
    use super::super::{Position, Resource, SnapshotV3, SnapshotV3Ref, WorldV3};
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Leaf {
        significance: i8,
        confidence: u8,
        occurrences: u32,
        kind: String,
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        optional: Option<u32>,
    }
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum Example {
        Unit,
        Newtype(Leaf),
        Tuple(Leaf, u8),
        Struct { confidence: u8, kind: String },
    }
    #[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sample {
        history: Vec<Leaf>,
        facts: BTreeMap<String, Leaf>,
        entities: BTreeMap<u64, Leaf>,
        variants: Vec<Example>,
        plain_string: String,
    }
    fn leaf() -> Leaf {
        Leaf {
            significance: -30,
            confidence: 80,
            occurrences: 23,
            kind: "~0".to_owned(),
            name: "literal ~1 名字".to_owned(),
            optional: None,
        }
    }
    #[test]
    fn frozen_aliases_are_unique_and_roundtrip_typed_fields_not_arbitrary_map_keys() {
        let (mut names, mut aliases) = (BTreeSet::new(), BTreeSet::new());
        for &(field, alias) in DICTIONARY {
            assert!(names.insert(field) && aliases.insert(alias));
            assert!(alias.starts_with('~') && !field.starts_with('~'));
            assert_eq!(encode_key(field), alias);
            assert_eq!(decode_key(alias), Some(field));
        }
        let l = leaf();
        let s = Sample {
            history: vec![l.clone(); 16],
            facts: BTreeMap::from([
                ("~0".to_owned(), l.clone()),
                ("significance".to_owned(), l.clone()),
            ]),
            entities: BTreeMap::from([(42, l.clone())]),
            variants: vec![
                Example::Unit,
                Example::Newtype(l.clone()),
                Example::Tuple(l, 7),
                Example::Struct {
                    confidence: 9,
                    kind: "~1".to_owned(),
                },
            ],
            plain_string: "~0 significance".to_owned(),
        };
        let canonical = serde_json::to_vec(&s).unwrap();
        let mut wire = Vec::new();
        write_dictionary_json(&mut wire, &s).unwrap();
        assert!(wire.len() < canonical.len());
        let json = std::str::from_utf8(&wire).unwrap();
        assert!(json.contains("\"~0\":-30")); // struct alias
        assert!(json.contains("\"~0\":{")); // arbitrary map key untouched
        assert!(json.contains("\"42\":{")); // numeric map key untouched
        assert!(json.contains("literal ~1 名字"));
        let restored: Sample = read_dictionary_json(wire.as_slice()).unwrap();
        assert_eq!(restored, s);
        assert_eq!(serde_json::to_vec(&restored).unwrap(), canonical);
    }
    #[test]
    fn unknown_wrong_context_and_duplicate_aliases_rejected_without_expansion() {
        #[derive(Debug, Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Only {
            confidence: u8,
        }
        let valid: Only = read_dictionary_json(br#"{"~1":4}"#.as_slice()).unwrap();
        assert_eq!(valid.confidence, 4);
        for input in [
            br#"{"~zz":4}"#.as_slice(),
            br#"{"~0":4}"#.as_slice(),
            br#"{"~1":4,"confidence":5}"#.as_slice(),
            br#"{"~1":4,"~1":5}"#.as_slice(),
            br#"{"~1":"not-numeric"}"#.as_slice(),
            br#"{"~1":4"#.as_slice(),
            br#"{"~1":4} {}"#.as_slice(),
        ] {
            assert!(
                read_dictionary_json::<_, Only>(input).is_err(),
                "{:?}",
                input
            );
        }
    }
    #[test]
    fn actual_v10_world_dictionary_roundtrip_keeps_canonical_bytes_hash_and_replay() {
        let mut a = WorldV3::synthetic_region_with_record_limit_v10(7, 64, 110_000).unwrap();
        a.enable_footpaths_v8().unwrap();
        a.gather(1, Resource::Wood, 8).unwrap();
        let _ = a.establish_settlement(1, "~0 actual").unwrap();
        a.advance(8, 17).unwrap();
        let hash = a.hash().unwrap();
        let canonical = a.to_json().unwrap();
        let snapshot = SnapshotV3Ref {
            version: 10,
            state: &a,
            hash: hash.clone(),
        };
        let mut encoded = Vec::new();
        write_dictionary_json(&mut encoded, &snapshot).unwrap();
        assert_eq!(a.dictionary_raw_bytes_v11().unwrap(), encoded.len() as u64);
        assert!(encoded.len() < canonical.len());
        let decoded: SnapshotV3 = read_dictionary_json(encoded.as_slice()).unwrap();
        let mut b = WorldV3::validate_snapshot(decoded).unwrap();
        assert_eq!(b.to_json().unwrap(), canonical);
        assert_eq!(b.hash().unwrap(), hash);
        assert_eq!(
            b.entity(1).unwrap().position(),
            a.entity(1).unwrap().position()
        );
        assert_eq!(
            b.ecology_snapshot_v9(Position::ORIGIN.chunk()).unwrap(),
            a.ecology_snapshot_v9(Position::ORIGIN.chunk()).unwrap()
        );
        a.advance(0, u32::MAX).unwrap();
        b.advance(0, u32::MAX).unwrap();
        assert_eq!(a.hash().unwrap(), b.hash().unwrap());
        let mut c = WorldV3::canonical_v10(7);
        c.advance(3, u32::MAX).unwrap();
        let mut out = Vec::new();
        write_dictionary_json(
            &mut out,
            &SnapshotV3Ref {
                version: 10,
                state: &c,
                hash: c.hash().unwrap(),
            },
        )
        .unwrap();
        let restored =
            WorldV3::validate_snapshot(read_dictionary_json(out.as_slice()).unwrap()).unwrap();
        assert_eq!(c.to_json().unwrap(), restored.to_json().unwrap());
    }
}
#[cfg(test)]
mod bounded_tests {
    use super::*;
    use std::{
        collections::BTreeMap,
        sync::atomic::{AtomicUsize, Ordering},
    };
    static DECODED: AtomicUsize = AtomicUsize::new(0);
    #[derive(Debug)]
    struct Counted;
    impl<'de> Deserialize<'de> for Counted {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let _ = u32::deserialize(d)?;
            DECODED.fetch_add(1, Ordering::Relaxed);
            Ok(Self)
        }
    }
    #[derive(Debug, Deserialize)]
    #[serde(rename = "History", deny_unknown_fields)]
    struct HistoryFixture {
        entries: Option<Vec<Counted>>,
    }
    #[test]
    fn actual_streaming_limits_stop_before_oversized_next_item_or_value() {
        // Field context must survive Option/typed struct alias and reject a
        // 25th historical memory before the value decoder is invoked.
        let input = format!("{{\"~K\":[{}]}}", vec!["1"; 25].join(","));
        DECODED.store(0, Ordering::Relaxed);
        assert!(read_dictionary_json::<_, HistoryFixture>(input.as_bytes()).is_err());
        assert_eq!(DECODED.load(Ordering::Relaxed), 24);
        let input = format!("{{\"~K\":[{}]}}", vec!["1"; 24].join(","));
        let ok: HistoryFixture = read_dictionary_json(input.as_bytes()).unwrap();
        assert_eq!(ok.entries.unwrap().len(), 24);
        // Generic sequence and map stop at the explicitly supplied bound,
        // not after building the entire hostile collection.
        DECODED.store(0, Ordering::Relaxed);
        let mut seq = serde_json::Deserializer::from_str("[1,2,3,4]");
        assert!(Vec::<Counted>::deserialize(Decode::limited(&mut seq, 3)).is_err());
        assert_eq!(DECODED.load(Ordering::Relaxed), 3);
        DECODED.store(0, Ordering::Relaxed);
        let mut map = serde_json::Deserializer::from_str("{\"1\":1,\"2\":2,\"3\":3}");
        assert!(BTreeMap::<u64, Counted>::deserialize(Decode::limited(&mut map, 2)).is_err());
        assert_eq!(DECODED.load(Ordering::Relaxed), 2);
        let mut exact = serde_json::Deserializer::from_str("{\"1\":1,\"2\":2}");
        assert_eq!(
            BTreeMap::<u64, Counted>::deserialize(Decode::limited(&mut exact, 2))
                .unwrap()
                .len(),
            2
        );
    }
}

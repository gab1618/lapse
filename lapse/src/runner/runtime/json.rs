use mlua::{UserData, UserDataMethods};

use mlua::serde::LuaSerdeExt as _;

pub struct LapseJsonApi;

impl UserData for LapseJsonApi {
  fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
    methods.add_method("decode", |lua, _this, content: mlua::LuaString| {
      let value: serde_json::Value = serde_json::from_slice(&content.as_bytes())
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not decode JSON: {}", err)))?;

      lua.to_value(&value)
    });
    methods.add_method("encode", |_lua, _this, value: mlua::Value| {
      serde_json::to_string(&value)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not encode JSON: {}", err)))
    });
  }
}

#[cfg(test)]
mod tests {
  use mlua::Lua;

  use super::LapseJsonApi;

  fn runtime() -> Lua {
    let lua = Lua::new();
    lua.globals().set("Json", LapseJsonApi).unwrap();
    lua
  }

  #[test]
  fn test_decodes_object() {
    let lua = runtime();

    let (name, age, first_tag, tags_len): (String, i64, String, i64) = lua
      .load(
        r#"
        local obj = Json:decode('{"name": "Jane", "age": 30, "tags": ["a", "b"]}')
        return obj.name, obj.age, obj.tags[1], #obj.tags
        "#,
      )
      .eval()
      .unwrap();

    assert_eq!(name, "Jane");
    assert_eq!(age, 30);
    assert_eq!(first_tag, "a");
    assert_eq!(tags_len, 2);
  }

  #[test]
  fn test_decode_null_is_json_null() {
    let lua = runtime();

    let is_null: bool = lua
      .load(r#"return Json:decode('{"value": null}').value == Json:decode('null')"#)
      .eval()
      .unwrap();

    assert!(is_null);
  }

  #[test]
  fn test_decode_invalid_json_errors() {
    let lua = runtime();

    let result = lua.load(r#"return Json:decode('{invalid')"#).exec();

    assert!(result.is_err());
  }

  #[test]
  fn test_encodes_values() {
    let lua = runtime();

    let encoded: String = lua
      .load(r#"return Json:encode({ name = "Jane", tags = { "a", "b" }, ok = true })"#)
      .eval()
      .unwrap();
    let encoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();

    assert_eq!(
      encoded,
      serde_json::json!({ "name": "Jane", "tags": ["a", "b"], "ok": true })
    );
  }

  #[test]
  fn test_encode_function_errors() {
    let lua = runtime();

    let result = lua.load(r#"return Json:encode(function() end)"#).exec();

    assert!(result.is_err());
  }

  #[test]
  fn test_roundtrip_keeps_empty_arrays_and_nulls() {
    let lua = runtime();

    let encoded: String = lua
      .load(r#"return Json:encode(Json:decode('{"items": [], "value": null}'))"#)
      .eval()
      .unwrap();
    let encoded: serde_json::Value = serde_json::from_str(&encoded).unwrap();

    assert_eq!(encoded, serde_json::json!({ "items": [], "value": null }));
  }
}

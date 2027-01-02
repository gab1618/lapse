# Lapse

![Logo](./assets/logo-white.svg)

[![License: GPL v3+](https://img.shields.io/badge/License-GPL%20v3%2B-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Http CLI focused on UX and git-heavy workflow

## Summary

Making requests from CLI can be very intimidating. I myself have tried some tools, and I always ended up falling back to Insomnia.

Lapse's design is built on top of files that will define the whole behavior.
Not only this simplifies the whole proccess of using it, but it also lets you use your favorite tools.

## Features

- Http requests
- Multipart/form requests
- Environments and variables
- Secrets
- Lua scripts and interpolation

## The anatomy of a Lapse space

```
├── .lapse
├── env
│   ├── secrets.json
│   ├── config.json
│   ├── variables.json
│   └── other-env
│       ├── secrets.json
│       ├── config.json
│       └── variables.json
├── lua
│   └── init.lua
├── documents
│   └── httpbin.ls
```

### Documents

This is how a Lapse document looks like

```md
@http
POST httpbin.org/post
Content-Type: application/json

{
  "name": "${Env.name}"
}

@doc
# Request documentation

Here is some valid markdown

```

Now, there is a lot to unpack here.

Documents contain a list of sections. Each section do something specific, and follow a specific syntax. In this case, we have the http and the doc sections.

We do have this interpolated value (`${Env.name}`), this is an env variable

These documents can be organized however you want, as long as they are inside of the `documents/` folder, you will be able to call them from their unique path.

### Env files

Env variable files are just json files with values. Any json valid value is accepted, even objects.

```json
{
  "name": "John"
}
```

Same goes for secrets.

### Lua

The `lua` dir contains lua code that executes on runner initialization. `lua/init.lua` is the entrypoint

```lua
Hooks:add({
  event = "pre-execution",
  handler = function(ctx)
    ctx.payload.url = "changed.com"
  end
})
```

In the initialization module, we can register hooks that trigger and can modify the payload as it goes.

We can also register scripts, which you can execute using `lapse run <script>`:

```lua
Lapse:register_script({
  name = "main",
  handler = function()
    print("Main script here!")
  end
})
```


### Secrets

Secrets are just like env variables, but they are not supposed to be tracked by VCS

```json
{
  "password": "shhhh"
}
```

## Commands

### Init

Initializes Lapse space at current dir, setting up some files and directories as well.

```shell
lapse init
```

### Ls

Lists all documents.

```shell
lapse ls
```

### execute

Executes a document. The query argument will be used to fuzzy search for the document. Should the search match more than one document, the user will be prompted a selector, which is also the behavior for when the query argument is omited.

Not every section is executable, and if the document has more than one executable one, lapse will use the first one.

```shell
lapse execute [query]
```

We also have an alias `do`:

```shell
lapse do [query]
```

The way it searches, it uses the document path as a string to query. So if we have something like:

```
├── .lapse
├── env
│   └── default.json
├── documents
│   ├── httpbin.ls
│   └── httpbin
│       └── get.ls
```

The searchable entries would be:

```
"httpbin"
"httpbin/get"
```

So, a query like "hg" would match the second entry.

### Run

Runs a script.

```shell
lapse run [query]
```

You can also use `script run`:

```bash
lapse script run [query]
```

### Script list

Lists all scripts.

```shell
lapse script ls
```

### Completion

Outputs the completion script to a given shell.

```shell
lapse completion <shell>
```

### Env ls

Lists all environments.

```shell
lapse env ls
```

### Env switch

Switches to an enviromnent.

```shell
lapse env switch [query]
```

### Log

Lists the latest execution results. If a index is given, it lists detailed info about the log

```shell
lapse log [index]
```

## Evaluation API

### Env table

If your env looks like this:

```json
{
  "name": "John"
}
```

You can access values like this:

```
POST https://names.com/${Env.name}
```

### Secrets table

If your secrets.json file looks like this

```json
{
  "password": "Shhhh"
}
```

You can access values like this:

```
POST https://auth.com/${Secret.password}
```

## Scripts API

### Request

Here is an example of a simple script that loads a document and execute its first section

```lua
local doc = Lapse:get_document("httpbin/get")
local result = Lapse:execute_section(doc[0])
print(result.status)
print(result.text)
print(result.duration)

for _, header in pairs(result.headers) do
  print(header.name, header.value)
end
```

## License

This project is licensed under the GNU General Public License
version 3 or later (GPL-3.0-or-later).

See [LICENSE](LICENSE) for the full license text.

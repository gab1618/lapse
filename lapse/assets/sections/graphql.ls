@graphql
https://google.com
header1: value1

{
  query GetUser {
    user(id: 1) {
      email
      name
    }
  }
}

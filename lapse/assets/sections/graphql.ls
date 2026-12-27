@graphql
header1: value1

query GetUser($id: String!) {
  user(id: $id) {
    name
    email
  }
}
{
  "id": "1"
}

/** { "api":1, "name":"Hello", "description":"Example script", "author":"TextBop", "icon":"", "tags":"example", "bias":0.5 } **/
function main(state) {
  state.postInfo("hello from script");
  state.insert(state.text + "\n(processed)");
}

/** { "api":1, "name":"Uppercase", "description":"Uppercase the selection", "author":"TextBop", "icon":"", "tags":"text,case", "bias":0.5 } **/
function main(state) {
  state.insert(state.text.toUpperCase());
}

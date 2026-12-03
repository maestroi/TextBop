/** { "api":1, "name":"Reverse", "description":"Reverse the selection", "author":"TextBop", "icon":"", "tags":"text", "bias":0.5 } **/
function main(state) {
  state.insert(state.text.split("").reverse().join(""));
}

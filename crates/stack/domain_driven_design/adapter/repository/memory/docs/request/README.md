# The request

`request::Request` is one change of the aggregates a handle sends to the actor of its repository, boxed
with the sending end of the channel of its response, so a request of any outcome travels through one
channel.

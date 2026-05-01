defmodule MessagingServiceWeb.ChannelView do
  use MessagingServiceWeb, :view
  alias MessagingServiceWeb.ChannelView

  def render("index.json", %{channels: channels}) do
    %{data: render_many(channels, ChannelView, "channel.json")}
  end

  def render("show.json", %{channel: channel}) do
    %{data: render_one(channel, ChannelView, "channel.json")}
  end

  def render("channel.json", %{channel: channel}) do
    %{id: channel.id,
      name: channel.name,
      description: channel.description,
      channel_type: channel.channel_type,
      workspace_id: channel.workspace_id,
      creator_id: channel.creator_id,
      is_archived: channel.is_archived}
  end
end
defmodule MessagingServiceWeb.ChannelController do
  use MessagingServiceWeb, :controller

  alias MessagingService.Messaging
  alias MessagingService.Messaging.Channel

  action_fallback MessagingServiceWeb.FallbackController

  def index(conn, _params) do
    channels = Messaging.list_channels()
    render(conn, :index, channels: channels)
  end

  def create(conn, %{"channel" => channel_params}) do
    with {:ok, %Channel{} = channel} <- Messaging.create_channel(channel_params) do
      conn
      |> put_status(:created)
      |> put_resp_header("location", ~p"/api/v1/channels/#{channel}")
      |> render(:show, channel: channel)
    end
  end

  def show(conn, %{"id" => id}) do
    channel = Messaging.get_channel!(id)
    render(conn, :show, channel: channel)
  end

  def update(conn, %{"id" => id, "channel" => channel_params}) do
    channel = Messaging.get_channel!(id)

    with {:ok, %Channel{} = channel} <- Messaging.update_channel(channel, channel_params) do
      render(conn, :show, channel: channel)
    end
  end

  def delete(conn, %{"id" => id}) do
    channel = Messaging.get_channel!(id)

    with {:ok, %Channel{}} <- Messaging.delete_channel(channel) do
      send_resp(conn, :no_content, "")
    end
  end
end
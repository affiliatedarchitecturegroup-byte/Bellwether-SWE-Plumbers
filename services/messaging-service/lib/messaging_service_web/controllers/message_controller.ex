defmodule MessagingServiceWeb.MessageController do
  use MessagingServiceWeb, :controller

  alias MessagingService.Messaging
  alias MessagingService.Messaging.Message

  action_fallback MessagingServiceWeb.FallbackController

  def index(conn, _params) do
    messages = Messaging.list_messages()
    render(conn, :index, messages: messages)
  end

  def create(conn, %{"message" => message_params}) do
    with {:ok, %Message{} = message} <- Messaging.create_message(message_params) do
      conn
      |> put_status(:created)
      |> put_resp_header("location", ~p"/api/v1/messages/#{message}")
      |> render(:show, message: message)
    end
  end

  def show(conn, %{"id" => id}) do
    message = Messaging.get_message!(id)
    render(conn, :show, message: message)
  end

  def update(conn, %{"id" => id, "message" => message_params}) do
    message = Messaging.get_message!(id)

    with {:ok, %Message{} = message} <- Messaging.update_message(message, message_params) do
      render(conn, :show, message: message)
    end
  end

  def delete(conn, %{"id" => id}) do
    message = Messaging.get_message!(id)

    with {:ok, %Message{}} <- Messaging.delete_message(message) do
      send_resp(conn, :no_content, "")
    end
  end

  def get_channel_messages(conn, %{"channel_id" => channel_id}) do
    messages = Messaging.get_channel_messages(channel_id)
    render(conn, :index, messages: messages)
  end

  def get_direct_messages(conn, %{"user_id_1" => user_id_1, "user_id_2" => user_id_2}) do
    messages = Messaging.get_direct_messages(user_id_1, user_id_2)
    render(conn, :index, messages: messages)
  end
end